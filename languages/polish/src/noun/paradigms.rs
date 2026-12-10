//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ka`, `babka`: the stem and `ka`). A stem in two pieces (`~e~`, `bębenek`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~aˇ`: `poeta`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem lemma: \"~- like obraz\"`: the slot's cells are `obraz`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, pl)
/// `gen_` (sg, pl)
/// `dat` (sg, pl)
/// `acc` (sg, pl)
/// `ins` (sg, pl)
/// `loc` (sg, pl)
/// `voc` (sg, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem gen_sg: $s1:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(gen_: $c2:tt, $c3:tt;)?
     $(dat: $c4:tt, $c5:tt;)?
     $(acc: $c6:tt, $c7:tt;)?
     $(ins: $c8:tt, $c9:tt;)?
     $(loc: $c10:tt, $c11:tt;)?
     $(voc: $c12:tt, $c13:tt;)?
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
    /// Like `obraz`: 4,208 words.
    Obraz,
    /// Like `babka`: 3,956 words.
    Babka,
    /// Like `założenie`: 3,941 words.
    Założenie,
    /// Like `forma`: 2,654 words.
    Forma,
    /// Like `linia`: 2,290 words.
    Linia,
    /// Like `sieć`: 1,435 words.
    Sieć,
    /// Like `różnica`: 1,070 words.
    Różnica,
    /// Like `język`: 800 words.
    Język,
    /// Like `ciąg`: 772 words.
    Ciąg,
    /// Like `gospodarz`: 759 words.
    Gospodarz,
    /// Like `chłopak`: 715 words.
    Chłopak,
    /// Like `drzewo`: 705 words.
    Drzewo,
    /// Like `bębenek`: 640 words.
    Bębenek,
    /// Like `życie`: 553 words.
    Życie,
    /// Like `baran`: 523 words.
    Baran,
    /// Like `wilk`: 424 words.
    Wilk,
    /// Like `dyrektor`: 366 words.
    Dyrektor,
    /// Like `klucz`: 294 words.
    Klucz,
    /// Like `baranek`: 280 words.
    Baranek,
    /// Like `sas`: 264 words.
    Sas,
    /// Like `poeta`: 262 words.
    Poeta,
    /// Like `sztuka`: 252 words.
    Sztuka,
    /// Like `panel`: 251 words.
    Panel,
    /// Like `pazur`: 234 words.
    Pazur,
    /// Like `jabłko`: 226 words.
    Jabłko,
    /// Like `kolorysta`: 220 words.
    Kolorysta,
    /// Like `nos`: 219 words.
    Nos,
    /// Like `powietrze`: 214 words.
    Powietrze,
    /// Like `stanowisko`: 207 words.
    Stanowisko,
    /// Like `przypadek`: 199 words.
    Przypadek,
    /// Like `biorca`: 182 words.
    Biorca,
    /// Like `studium`: 169 words.
    Studium,
    /// Like `garniec`: 159 words.
    Garniec,
    /// Like `dobrodziej`: 153 words.
    Dobrodziej,
    /// Like `radny`: 150 words.
    Radny,
    /// Like `patron`: 146 words.
    Patron,
    /// Like `rodzaj`: 142 words.
    Rodzaj,
    /// Like `pedant`: 139 words.
    Pedant,
    /// Like `stara`: 136 words.
    Stara,
    /// Like `figura`: 135 words.
    Figura,
    /// Like `chrystusowiec`: 133 words.
    Chrystusowiec,
    /// Like `braha`: 126 words.
    Braha,
    /// Like `gorzowianin`: 123 words.
    Gorzowianin,
    /// Like `gardło`: 110 words.
    Gardło,
    /// Like `agent`: 109 words.
    Agent,
    /// Like `świadek`: 103 words.
    Świadek,
    /// Like `wybór`: 101 words.
    Wybór,
    /// Like `ksieni`: 96 words.
    Ksieni,
    /// Like `moc`: 93 words.
    Moc,
    /// Like `bykowiec`: 90 words.
    Bykowiec,
    /// Like `głowa`: 90 words.
    Głowa,
    /// Like `gody`: 87 words.
    Gody,
    /// Like `animusz`: 86 words.
    Animusz,
    /// Like `blizna`: 85 words.
    Blizna,
    /// Like `teatr`: 84 words.
    Teatr,
    /// Like `strateg`: 78 words.
    Strateg,
    /// Like `live`: 74 words.
    Live,
    /// Like `pytel`: 73 words.
    Pytel,
    /// Like `bożę`: 69 words.
    Bożę,
    /// Like `jaszczur`: 64 words.
    Jaszczur,
    /// Like `szaleniec`: 64 words.
    Szaleniec,
    /// Like `robot`: 63 words.
    Robot,
    /// Like `bot`: 62 words.
    Bot,
    /// Like `aerya`: 59 words.
    Aerya,
    /// Like `porękawiczne`: 59 words.
    Porękawiczne,
    /// Like `dudy`: 55 words.
    Dudy,
    /// Like `piec`: 53 words.
    Piec,
    /// Like `koniec`: 51 words.
    Koniec,
    /// Like `sanki`: 49 words.
    Sanki,
    /// Like `przestrzeń`: 48 words.
    Przestrzeń,
    /// Like `obóz`: 48 words.
    Obóz,
    /// Like `grzebień`: 47 words.
    Grzebień,
    /// Like `preliminaria`: 45 words.
    Preliminaria,
    /// Like `neofita`: 45 words.
    Neofita,
    /// Like `stosunki`: 42 words.
    Stosunki,
    /// Like `powód`: 42 words.
    Powód,
    /// Like `król`: 38 words.
    Król,
    /// Like `pokój`: 37 words.
    Pokój,
    /// Like `bóbr`: 37 words.
    Bóbr,
    /// Like `wojna`: 36 words.
    Wojna,
    /// Like `jeleń`: 35 words.
    Jeleń,
    /// Like `postać`: 35 words.
    Postać,
    /// Like `peryferie`: 34 words.
    Peryferie,
    /// Like `funt`: 33 words.
    Funt,
    /// Like `kufer`: 32 words.
    Kufer,
    /// Like `nadzieja`: 31 words.
    Nadzieja,
    /// Like `lis`: 31 words.
    Lis,
    /// Like `łańcuch`: 31 words.
    Łańcuch,
    /// Like `robak`: 30 words.
    Robak,
    /// Like `przechera`: 29 words.
    Przechera,
    /// Like `szyja`: 28 words.
    Szyja,
    /// Like `paliwoda`: 28 words.
    Paliwoda,
    /// Like `figiel`: 27 words.
    Figiel,
    /// Like `palec`: 27 words.
    Palec,
    /// Like `swak`: 26 words.
    Swak,
    /// Like `serce`: 25 words.
    Serce,
    /// Like `raróg`: 25 words.
    Raróg,
    /// Like `czerwoniec`: 24 words.
    Czerwoniec,
    /// Like `zrąb`: 24 words.
    Zrąb,
    /// Like `panna`: 24 words.
    Panna,
    /// Like `krosta`: 23 words.
    Krosta,
    /// Like `dół`: 21 words.
    Dół,
    /// Like `generał`: 21 words.
    Generał,
    /// Like `kąt`: 21 words.
    Kąt,
    /// Like `próg`: 20 words.
    Próg,
    /// Like `wróbel`: 20 words.
    Wróbel,
    /// Like `mołojec`: 19 words.
    Mołojec,
    /// Like `wicher`: 19 words.
    Wicher,
    /// Like `warchoł`: 18 words.
    Warchoł,
    /// Like `niemowa`: 18 words.
    Niemowa,
    /// Like `złe`: 17 words.
    Złe,
    /// Like `piętro`: 17 words.
    Piętro,
    /// Like `luty`: 17 words.
    Luty,
    /// Like `ziarno`: 17 words.
    Ziarno,
    /// Like `rezonans`: 16 words.
    Rezonans,
    /// Like `rozgrywający`: 16 words.
    Rozgrywający,
    /// Like `rzeź`: 16 words.
    Rzeź,
    /// Like `hycel`: 16 words.
    Hycel,
    /// Like `grodza`: 15 words.
    Grodza,
    /// Like `łoś`: 15 words.
    Łoś,
    /// Like `foryś`: 14 words.
    Foryś,
    /// Like `kochanieńki`: 14 words.
    Kochanieńki,
    /// Like `kupiec`: 14 words.
    Kupiec,
    /// Like `szefowa`: 14 words.
    Szefowa,
    /// Like `krew`: 14 words.
    Krew,
    /// Like `oskarżony`: 14 words.
    Oskarżony,
    /// Like `żigolo`: 14 words.
    Żigolo,
    /// Like `gps`: 14 words.
    Gps,
    /// Like `noga`: 14 words.
    Noga,
    /// Like `rajca`: 13 words.
    Rajca,
    /// Like `dynia`: 13 words.
    Dynia,
    /// Like `chorągiew`: 13 words.
    Chorągiew,
    /// Like `zjazd`: 13 words.
    Zjazd,
    /// Like `mamusia`: 13 words.
    Mamusia,
    /// Like `pauper`: 13 words.
    Pauper,
    /// Like `bliźni`: 13 words.
    Bliźni,
    /// Like `studio`: 12 words.
    Studio,
    /// Like `mały`: 12 words.
    Mały,
    /// Like `okno`: 12 words.
    Okno,
    /// Like `ramię`: 12 words.
    Ramię,
    /// Like `bańka`: 12 words.
    Bańka,
    /// Like `nożyce`: 11 words.
    Nożyce,
    /// Like `odpowiedź`: 11 words.
    Odpowiedź,
    /// Like `łowczy`: 11 words.
    Łowczy,
    /// Like `łosoś`: 11 words.
    Łosoś,
    /// Like `giez`: 11 words.
    Giez,
    /// Like `kiła`: 10 words.
    Kiła,
    /// Like `żółw`: 10 words.
    Żółw,
    /// Like `władyka`: 10 words.
    Władyka,
    /// Like `nieumarły`: 10 words.
    Nieumarły,
    /// Like `łazęga`: 10 words.
    Łazęga,
    /// Like `krąg`: 10 words.
    Krąg,
    /// Like `kopeć`: 10 words.
    Kopeć,
    /// Like `wiciądz`: 10 words.
    Wiciądz,
    /// Like `hardcore`: 9 words.
    Hardcore,
    /// Like `arbiter`: 9 words.
    Arbiter,
    /// Like `akta`: 9 words.
    Akta,
    /// Like `łabędź`: 9 words.
    Łabędź,
    /// Like `sunia`: 9 words.
    Sunia,
    /// Like `obrót`: 9 words.
    Obrót,
    /// Like `soczeń`: 9 words.
    Soczeń,
    /// Like `kicia`: 9 words.
    Kicia,
    /// Like `miś`: 9 words.
    Miś,
    /// Like `szkoła`: 9 words.
    Szkoła,
    /// Like `kolugo`: 9 words.
    Kolugo,
    /// Like `bóbr`: 8 words.
    Bóbr2,
    /// Like `kuluary`: 8 words.
    Kuluary,
    /// Like `łaziec`: 8 words.
    Łaziec,
    /// Like `andrzejki`: 8 words.
    Andrzejki,
    /// Like `igła`: 8 words.
    Igła,
    /// Like `kleszcz`: 8 words.
    Kleszcz,
    /// Like `chudzina`: 8 words.
    Chudzina,
    /// Like `swat`: 8 words.
    Swat,
    /// Like `ożóg`: 8 words.
    Ożóg,
    /// Like `ukrainiec`: 8 words.
    Ukrainiec,
    /// Like `szpenio`: 8 words.
    Szpenio,
    /// Like `szew`: 8 words.
    Szew,
    /// Like `ucho`: 7 words.
    Ucho,
    /// Like `drożdże`: 7 words.
    Drożdże,
    /// Like `lelek`: 7 words.
    Lelek,
    /// Like `sypialny`: 7 words.
    Sypialny,
    /// Like `gusła`: 7 words.
    Gusła,
    /// Like `kochanieńka`: 7 words.
    Kochanieńka,
    /// Like `finanse`: 7 words.
    Finanse,
    /// Like `pożerca`: 7 words.
    Pożerca,
    /// Like `nomada`: 7 words.
    Nomada,
    /// Like `modrzew`: 7 words.
    Modrzew,
    /// Like `perła`: 6 words.
    Perła,
    /// Like `fax`: 6 words.
    Fax,
    /// Like `kapo`: 6 words.
    Kapo,
    /// Like `wzorzec`: 6 words.
    Wzorzec,
    /// Like `lagier`: 6 words.
    Lagier,
    /// Like `piekło`: 6 words.
    Piekło,
    /// Like `cielec`: 6 words.
    Cielec,
    /// Like `bodziec`: 6 words.
    Bodziec,
    /// Like `ankier`: 6 words.
    Ankier,
    /// Like `bruzda`: 6 words.
    Bruzda,
    /// Like `satelita`: 6 words.
    Satelita,
    /// Like `rożen`: 6 words.
    Rożen,
    /// Like `trójliść`: 6 words.
    Trójliść,
    /// Like `kolega`: 6 words.
    Kolega,
    /// Like `ogar`: 5 words.
    Ogar,
    /// Like `pole`: 5 words.
    Pole,
    /// Like `stary`: 5 words.
    Stary,
    /// Like `jaśniepani`: 5 words.
    Jaśniepani,
    /// Like `cygan`: 5 words.
    Cygan,
    /// Like `gródź`: 5 words.
    Gródź,
    /// Like `sędzia`: 5 words.
    Sędzia,
    /// Like `dziaduś`: 5 words.
    Dziaduś,
    /// Like `handel`: 5 words.
    Handel,
    /// Like `chochoł`: 5 words.
    Chochoł,
    /// Like `boć`: 5 words.
    Boć,
    /// Like `topór`: 5 words.
    Topór,
    /// Like `kozodój`: 5 words.
    Kozodój,
    /// Like `peso`: 5 words.
    Peso,
    /// Like `turkuć`: 5 words.
    Turkuć,
    /// Like `igrzec`: 5 words.
    Igrzec,
    /// Like `brzusiec`: 5 words.
    Brzusiec,
    /// Like `suseł`: 5 words.
    Suseł,
    /// Like `matrix`: 4 words.
    Matrix,
    /// Like `rup`: 4 words.
    Rup,
    /// Like `krzesany`: 4 words.
    Krzesany,
    /// Like `tragi`: 4 words.
    Tragi,
    /// Like `koło`: 4 words.
    Koło,
    /// Like `babcia`: 4 words.
    Babcia,
    /// Like `ołów`: 4 words.
    Ołów,
    /// Like `amerykanin`: 4 words.
    Amerykanin,
    /// Like `paznokieć`: 4 words.
    Paznokieć,
    /// Like `pieszy`: 4 words.
    Pieszy,
    /// Like `córuś`: 4 words.
    Córuś,
    /// Like `krabołów`: 4 words.
    Krabołów,
    /// Like `węzeł`: 4 words.
    Węzeł,
    /// Like `nadczłowiek`: 4 words.
    Nadczłowiek,
    /// Like `misiek`: 4 words.
    Misiek,
    /// Like `szmaja`: 4 words.
    Szmaja,
    /// Like `kruszec`: 4 words.
    Kruszec,
    /// Like `watażka`: 4 words.
    Watażka,
    /// Like `kaszuba`: 4 words.
    Kaszuba,
    /// Like `grzebuła`: 4 words.
    Grzebuła,
    /// Like `gamuła`: 4 words.
    Gamuła,
    /// Like `homarzec`: 4 words.
    Homarzec,
    /// Like `łupień`: 4 words.
    Łupień,
    /// Like `kościec`: 4 words.
    Kościec,
    /// Like `toinowate`: 4 words.
    Toinowate,
    /// Like `hasło`: 4 words.
    Hasło,
    /// Like `sierpień`: 4 words.
    Sierpień,
    /// Like `mms`: 4 words.
    Mms,
    /// Like `chłop`: 4 words.
    Chłop,
    /// Like `miara`: 4 words.
    Miara,
    /// Like `wsio`: 4 words.
    Wsio,
    /// Like `like`: 4 words.
    Like,
    /// Like `kuchnia`: 3 words.
    Kuchnia,
    /// Like `ogień`: 3 words.
    Ogień,
    /// Like `ubikwist`: 3 words.
    Ubikwist,
    /// Like `akonto`: 3 words.
    Akonto,
    /// Like `brzdąc`: 3 words.
    Brzdąc,
    /// Like `sosna`: 3 words.
    Sosna,
    /// Like `kwiat`: 3 words.
    Kwiat,
    /// Like `brat`: 3 words.
    Brat,
    /// Like `robota`: 3 words.
    Robota,
    /// Like `cudo`: 3 words.
    Cudo,
    /// Like `pismo`: 3 words.
    Pismo,
    /// Like `słoń`: 3 words.
    Słoń,
    /// Like `ciało`: 3 words.
    Ciało,
    /// Like `wrzesień`: 3 words.
    Wrzesień,
    /// Like `dzień`: 3 words.
    Dzień,
    /// Like `mnich`: 3 words.
    Mnich,
    /// Like `pierś`: 3 words.
    Pierś,
    /// Like `dłoń`: 3 words.
    Dłoń,
    /// Like `sylwester`: 3 words.
    Sylwester,
    /// Like `kudły`: 3 words.
    Kudły,
    /// Like `dziecko`: 3 words.
    Dziecko,
    /// Like `woźnica`: 3 words.
    Woźnica,
    /// Like `dola`: 3 words.
    Dola,
    /// Like `książę`: 3 words.
    Książę,
    /// Like `mamcia`: 3 words.
    Mamcia,
    /// Like `szczygieł`: 3 words.
    Szczygieł,
    /// Like `księga`: 3 words.
    Księga,
    /// Like `oryl`: 3 words.
    Oryl,
    /// Like `ociec`: 3 words.
    Ociec,
    /// Like `roczeń`: 3 words.
    Roczeń,
    /// Like `karzeł`: 3 words.
    Karzeł,
    /// Like `kwadrans`: 3 words.
    Kwadrans,
    /// Like `święta`: 3 words.
    Święta,
    /// Like `czecheł`: 3 words.
    Czecheł,
    /// Like `cakiel`: 3 words.
    Cakiel,
    /// Like `opój`: 3 words.
    Opój,
    /// Like `koleżka`: 3 words.
    Koleżka,
    /// Like `atmosferyki`: 1 word.
    Atmosferyki,
    /// Like `bodziszkowate`: 1 word.
    Bodziszkowate,
    /// Like `bakembardy`: 1 word.
    Bakembardy,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 291] = [
        Declension::Obraz,
        Declension::Babka,
        Declension::Założenie,
        Declension::Forma,
        Declension::Linia,
        Declension::Sieć,
        Declension::Różnica,
        Declension::Język,
        Declension::Ciąg,
        Declension::Gospodarz,
        Declension::Chłopak,
        Declension::Drzewo,
        Declension::Bębenek,
        Declension::Życie,
        Declension::Baran,
        Declension::Wilk,
        Declension::Dyrektor,
        Declension::Klucz,
        Declension::Baranek,
        Declension::Sas,
        Declension::Poeta,
        Declension::Sztuka,
        Declension::Panel,
        Declension::Pazur,
        Declension::Jabłko,
        Declension::Kolorysta,
        Declension::Nos,
        Declension::Powietrze,
        Declension::Stanowisko,
        Declension::Przypadek,
        Declension::Biorca,
        Declension::Studium,
        Declension::Garniec,
        Declension::Dobrodziej,
        Declension::Radny,
        Declension::Patron,
        Declension::Rodzaj,
        Declension::Pedant,
        Declension::Stara,
        Declension::Figura,
        Declension::Chrystusowiec,
        Declension::Braha,
        Declension::Gorzowianin,
        Declension::Gardło,
        Declension::Agent,
        Declension::Świadek,
        Declension::Wybór,
        Declension::Ksieni,
        Declension::Moc,
        Declension::Bykowiec,
        Declension::Głowa,
        Declension::Gody,
        Declension::Animusz,
        Declension::Blizna,
        Declension::Teatr,
        Declension::Strateg,
        Declension::Live,
        Declension::Pytel,
        Declension::Bożę,
        Declension::Jaszczur,
        Declension::Szaleniec,
        Declension::Robot,
        Declension::Bot,
        Declension::Aerya,
        Declension::Porękawiczne,
        Declension::Dudy,
        Declension::Piec,
        Declension::Koniec,
        Declension::Sanki,
        Declension::Przestrzeń,
        Declension::Obóz,
        Declension::Grzebień,
        Declension::Preliminaria,
        Declension::Neofita,
        Declension::Stosunki,
        Declension::Powód,
        Declension::Król,
        Declension::Pokój,
        Declension::Bóbr,
        Declension::Wojna,
        Declension::Jeleń,
        Declension::Postać,
        Declension::Peryferie,
        Declension::Funt,
        Declension::Kufer,
        Declension::Nadzieja,
        Declension::Lis,
        Declension::Łańcuch,
        Declension::Robak,
        Declension::Przechera,
        Declension::Szyja,
        Declension::Paliwoda,
        Declension::Figiel,
        Declension::Palec,
        Declension::Swak,
        Declension::Serce,
        Declension::Raróg,
        Declension::Czerwoniec,
        Declension::Zrąb,
        Declension::Panna,
        Declension::Krosta,
        Declension::Dół,
        Declension::Generał,
        Declension::Kąt,
        Declension::Próg,
        Declension::Wróbel,
        Declension::Mołojec,
        Declension::Wicher,
        Declension::Warchoł,
        Declension::Niemowa,
        Declension::Złe,
        Declension::Piętro,
        Declension::Luty,
        Declension::Ziarno,
        Declension::Rezonans,
        Declension::Rozgrywający,
        Declension::Rzeź,
        Declension::Hycel,
        Declension::Grodza,
        Declension::Łoś,
        Declension::Foryś,
        Declension::Kochanieńki,
        Declension::Kupiec,
        Declension::Szefowa,
        Declension::Krew,
        Declension::Oskarżony,
        Declension::Żigolo,
        Declension::Gps,
        Declension::Noga,
        Declension::Rajca,
        Declension::Dynia,
        Declension::Chorągiew,
        Declension::Zjazd,
        Declension::Mamusia,
        Declension::Pauper,
        Declension::Bliźni,
        Declension::Studio,
        Declension::Mały,
        Declension::Okno,
        Declension::Ramię,
        Declension::Bańka,
        Declension::Nożyce,
        Declension::Odpowiedź,
        Declension::Łowczy,
        Declension::Łosoś,
        Declension::Giez,
        Declension::Kiła,
        Declension::Żółw,
        Declension::Władyka,
        Declension::Nieumarły,
        Declension::Łazęga,
        Declension::Krąg,
        Declension::Kopeć,
        Declension::Wiciądz,
        Declension::Hardcore,
        Declension::Arbiter,
        Declension::Akta,
        Declension::Łabędź,
        Declension::Sunia,
        Declension::Obrót,
        Declension::Soczeń,
        Declension::Kicia,
        Declension::Miś,
        Declension::Szkoła,
        Declension::Kolugo,
        Declension::Bóbr2,
        Declension::Kuluary,
        Declension::Łaziec,
        Declension::Andrzejki,
        Declension::Igła,
        Declension::Kleszcz,
        Declension::Chudzina,
        Declension::Swat,
        Declension::Ożóg,
        Declension::Ukrainiec,
        Declension::Szpenio,
        Declension::Szew,
        Declension::Ucho,
        Declension::Drożdże,
        Declension::Lelek,
        Declension::Sypialny,
        Declension::Gusła,
        Declension::Kochanieńka,
        Declension::Finanse,
        Declension::Pożerca,
        Declension::Nomada,
        Declension::Modrzew,
        Declension::Perła,
        Declension::Fax,
        Declension::Kapo,
        Declension::Wzorzec,
        Declension::Lagier,
        Declension::Piekło,
        Declension::Cielec,
        Declension::Bodziec,
        Declension::Ankier,
        Declension::Bruzda,
        Declension::Satelita,
        Declension::Rożen,
        Declension::Trójliść,
        Declension::Kolega,
        Declension::Ogar,
        Declension::Pole,
        Declension::Stary,
        Declension::Jaśniepani,
        Declension::Cygan,
        Declension::Gródź,
        Declension::Sędzia,
        Declension::Dziaduś,
        Declension::Handel,
        Declension::Chochoł,
        Declension::Boć,
        Declension::Topór,
        Declension::Kozodój,
        Declension::Peso,
        Declension::Turkuć,
        Declension::Igrzec,
        Declension::Brzusiec,
        Declension::Suseł,
        Declension::Matrix,
        Declension::Rup,
        Declension::Krzesany,
        Declension::Tragi,
        Declension::Koło,
        Declension::Babcia,
        Declension::Ołów,
        Declension::Amerykanin,
        Declension::Paznokieć,
        Declension::Pieszy,
        Declension::Córuś,
        Declension::Krabołów,
        Declension::Węzeł,
        Declension::Nadczłowiek,
        Declension::Misiek,
        Declension::Szmaja,
        Declension::Kruszec,
        Declension::Watażka,
        Declension::Kaszuba,
        Declension::Grzebuła,
        Declension::Gamuła,
        Declension::Homarzec,
        Declension::Łupień,
        Declension::Kościec,
        Declension::Toinowate,
        Declension::Hasło,
        Declension::Sierpień,
        Declension::Mms,
        Declension::Chłop,
        Declension::Miara,
        Declension::Wsio,
        Declension::Like,
        Declension::Kuchnia,
        Declension::Ogień,
        Declension::Ubikwist,
        Declension::Akonto,
        Declension::Brzdąc,
        Declension::Sosna,
        Declension::Kwiat,
        Declension::Brat,
        Declension::Robota,
        Declension::Cudo,
        Declension::Pismo,
        Declension::Słoń,
        Declension::Ciało,
        Declension::Wrzesień,
        Declension::Dzień,
        Declension::Mnich,
        Declension::Pierś,
        Declension::Dłoń,
        Declension::Sylwester,
        Declension::Kudły,
        Declension::Dziecko,
        Declension::Woźnica,
        Declension::Dola,
        Declension::Książę,
        Declension::Mamcia,
        Declension::Szczygieł,
        Declension::Księga,
        Declension::Oryl,
        Declension::Ociec,
        Declension::Roczeń,
        Declension::Karzeł,
        Declension::Kwadrans,
        Declension::Święta,
        Declension::Czecheł,
        Declension::Cakiel,
        Declension::Opój,
        Declension::Koleżka,
        Declension::Atmosferyki,
        Declension::Bodziszkowate,
        Declension::Bakembardy,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 291] = [
    // Obraz: 4,208 words (gratis, swap, abandon, abdomen, abort, on).
    declension!("obraz", 4208, "~", [gender: MasculineInanimate];
    stem lemma: "~- like obraz";
    stem gen_sg: "~- like obraz";
    voc: _, derived;
    ),
    // Babka: 3,956 words (matka, dziewczynka, mrówka, kaczka, matematyka, dziwka).
    declension!("babka", 3956, "~ka", [gender: Feminine];
    stem lemma: "~k- like babka";
    nom: _, "~ki";
    gen_: "~ki", "~ek";
    dat: "~ce", "~kom";
    ins: "~ką", "~kami";
    loc: "~ce", "~kach";
    voc: "~ko", _;
    ),
    // Założenie: 3,941 words (mulczowanie, wykształcenie, śniadanie, widzenie, skrzyżowanie, kochanie).
    declension!("założenie", 3941, "~nie", [gender: Neuter];
    stem lemma: "~nie- like obraz";
    nom: _, "~nia";
    gen_: "~nia", "~ń";
    dat: "~niu", "~niom";
    ins: "~niem", "~niami";
    loc: "~niu", "~niach";
    voc: "~nie", _;
    ),
    // Forma: 2,654 words (arietta, henna, magenta, tuba, zebra, lama). Like Obraz, except in 5 cells: gen sg, gen pl, dat sg, ins sg, voc sg.
    declension!("forma", 2654, "~a", [gender: Feminine], like Obraz;
    stem lemma: "~- like babka";
    gen_: "~y", "~";
    dat: "~ie", _;
    ins: "~ą", _;
    voc: "~o", _;
    ),
    // Linia: 2,290 words (aria, koala, impala, sepia, tortilla, familia). Like Forma, except in 5 cells: nom pl, gen sg, gen pl, dat sg, loc sg.
    declension!("linia", 2290, "~a", [gender: Feminine], like Forma;
    nom: _, "~e";
    gen_: "~i", "~i";
    dat: "~i", _;
    loc: "~i", _;
    ),
    // Sieć: 1,435 words (długość, miłość, wysokość, kość, przyjemność, żółć).
    declension!("sieć", 1435, "~ć", [gender: Feminine];
    stem lemma: "~ć- like obraz";
    stem gen_sg: "~ci- like sieć";
    voc: _, derived;
    ),
    // Różnica: 1,070 words (pizza, cebula, wieża, pula, cola, tarantula). Like Forma, except in 3 cells: nom pl, dat sg, loc sg.
    declension!("różnica", 1070, "~a", [gender: Feminine], like Forma;
    nom: _, "~e";
    dat: "~y", _;
    loc: "~y", _;
    ),
    // Język: 800 words (słownik, musik, bug, nick, wok, pik). Like Obraz, except in 1 cell: voc pl.
    declension!("język", 800, "~", [gender: MasculineInanimate], like Obraz;
    stem gen_sg: "~- like język";
    voc: _, derived;
    ),
    // Ciąg: 772 words (bank, meeting, gag, balik, barak, talk). Like Język, except in 1 cell: gen sg.
    declension!("ciąg", 772, "~", [gender: MasculineInanimate], like Język;
    gen_: "~u", _;
    ),
    // Gospodarz: 759 words (nauczyciel, baseball, softball, idol, troll, quetzal). Like Język, except in 1 cell: voc pl.
    declension!("gospodarz", 759, "~", like Język;
    stem lemma: "~- like gospodarz";
    stem gen_sg: "~- like gospodarz";
    voc: _, derived;
    ),
    // Chłopak: 715 words (chłopak, rock, uzbek, stoik, alkoholik, beatnik).
    declension!("chłopak", 715, "~k", [gender: MasculinePersonal];
    stem lemma: "~k- like gospodarz";
    nom: _, "~cy";
    gen_: "~ka", "~ków";
    dat: "~kowi", "~kom";
    ins: "~kiem", "~kami";
    loc: "~ku", "~kach";
    voc: "~ku", _;
    ),
    // Drzewo: 705 words (pseudo, tempo, sombrero, limo, kimono, co). Like Forma, except in 4 cells: nom pl, gen sg, dat sg, ins sg.
    declension!("drzewo", 705, "~o", [gender: Neuter], like Forma;
    stem lemma: "~o- like obraz";
    nom: _, "~a";
    gen_: "~a", _;
    dat: "~u", _;
    ins: "~em", _;
    ),
    // Bębenek: 640 words (kwiatek, jeden, podwieczorek, zaimek, ogórek, ogonek).
    declension!("bębenek", 640, "~e~", [gender: MasculineInanimate];
    stem lemma: "~e~- like obraz";
    stem gen_sg: "~~- like język";
    voc: _, derived;
    ),
    // Życie: 553 words (zdjęcie, nadużycie, wyjście, życie, picie, kopnięcie).
    declension!("życie", 553, "~cie", [gender: Neuter];
    stem lemma: "~cie- like obraz";
    nom: _, "~cia";
    gen_: "~cia", "~ć";
    dat: "~ciu", "~ciom";
    ins: "~ciem", "~ciami";
    loc: "~ciu", "~ciach";
    voc: "~cie", _;
    ),
    // Baran: 523 words (as, ban, won, humanoid, jaguar, elf). Like Obraz, except in 1 cell: gen sg.
    declension!("baran", 523, "~", like Obraz;
    stem lemma: "~- like gospodarz";
    gen_: "~a", _;
    ),
    // Wilk: 424 words (drink, york, wack, blog, ptak, wilk). Like Język.
    declension!("wilk", 424, "~", like Język;
    stem lemma: "~- like gospodarz";
    ),
    // Dyrektor: 366 words (writer, matador, premier, operator, puer, barber). Like Baran, except in 3 cells: nom pl, loc sg, voc sg.
    declension!("dyrektor", 366, "~", [gender: MasculinePersonal], like Baran;
    nom: _, "~zy";
    loc: "~ze", _;
    voc: "~ze", _;
    ),
    // Klucz: 294 words (bel, oral, real, mail, label, anal). Like Gospodarz, except in 1 cell: acc sg.
    declension!("klucz", 294, "~", [gender: MasculineInanimate], like Gospodarz;
    acc: "~", _;
    ),
    // Baranek: 280 words (berek, turek, fenek, kotek, głupek, kanarek). Like Bębenek, except in 1 cell: acc sg.
    declension!("baranek", 280, "~e~", like Bębenek;
    acc: "~~a", _;
    ),
    // Sas: 264 words (businessman, down, shogun, mason, cherub, fan). Like Baran, except in 1 cell: nom pl.
    declension!("sas", 264, "~", [gender: MasculinePersonal], like Baran;
    nom: _, "~i";
    ),
    // Poeta: 262 words (poeta, idiota, andabata, telefonista, barista, homoseksualista). Like Kaszuba with `ˇ` after each pattern.
    declension!("poeta", 262, "~aˇ", [gender: MasculinePersonal], like Kaszuba with "ˇ";
    ),
    // Sztuka: 252 words (fizyka, suka, deka, baka, politechnika, pika). Like Babka, except in 1 cell: gen pl.
    declension!("sztuka", 252, "~ka", [gender: Feminine], like Babka;
    gen_: _, "~k";
    ),
    // Panel: 251 words (deal, mundial, industrial, musical, symbol, bal). Like Klucz, except in 2 cells: gen sg, gen pl.
    declension!("panel", 251, "~", [gender: MasculineInanimate], like Klucz;
    gen_: "~u", "~i";
    ),
    // Pazur: 234 words (absorber, router, laser, gender, ar, generator). Like Dyrektor, except in 3 cells: nom pl, acc sg, acc pl.
    declension!("pazur", 234, "~", [gender: MasculineInanimate], like Dyrektor;
    nom: _, "~y";
    acc: "~", "~y";
    ),
    // Jabłko: 226 words (oko, jabłko, ciastko, jajko, łóżko, zło). Like Bębenek, except in 4 cells: nom pl, gen pl, dat sg, voc sg.
    declension!("jabłko", 226, "~~o", [gender: Neuter], like Bębenek;
    stem lemma: "~~o- like obraz";
    nom: _, "~~a";
    gen_: _, "~e~";
    dat: "~~u", _;
    voc: "~~o", _;
    ),
    // Kolorysta: 220 words (starosta, żyrondysta, traktorzysta, noblista, czołgista, maturzysta).
    declension!("kolorysta", 220, "~sta", [gender: MasculinePersonal];
    stem lemma: "~st- like babka";
    nom: _, "~ści";
    gen_: "~sty", "~stów";
    dat: "~ście", "~stom";
    ins: "~stą", "~stami";
    loc: "~ście", "~stach";
    voc: "~sto", _;
    ),
    // Nos: 219 words (van, om, penis, klin, gram, gem). Like Obraz, except in 1 cell: gen sg.
    declension!("nos", 219, "~", [gender: MasculineInanimate], like Obraz;
    gen_: "~a", _;
    ),
    // Powietrze: 214 words (image, college, cache, quiche, freestyle, cringe). Like Klucz with `` after each pattern (`e` after ~), except in 3 cells: nom pl, dat sg, voc sg.
    declension!("powietrze", 214, "~e", like Klucz with "", "e" after "~";
    nom: _, "~a";
    dat: "~u", _;
    voc: "~e", _;
    ),
    // Stanowisko: 207 words (echo, embargo, bingo, logo, tango, ucho). Like Drzewo, except in 2 cells: ins sg, loc sg.
    declension!("stanowisko", 207, "~o", [gender: Neuter], like Drzewo;
    ins: "~iem", _;
    loc: "~u", _;
    ),
    // Przypadek: 199 words (budynek, poniedziałek, wtorek, czwartek, piątek, porządek). Like Bębenek, except in 1 cell: gen sg.
    declension!("przypadek", 199, "~e~", [gender: MasculineInanimate], like Bębenek;
    gen_: "~~u", _;
    ),
    // Biorca: 182 words (samobójca, kierowca, przestępca, kłamca, morderca, najemca). Like Różnica, except in 2 cells: nom pl, gen pl.
    declension!("biorca", 182, "~a", [gender: MasculinePersonal], like Różnica;
    nom: _, "~y";
    gen_: _, "~ów";
    ),
    // Studium: 169 words (petroleum, minimum, medium, interregnum, addendum, monstrum).
    declension!("studium", 169, "~um", [gender: Neuter];
    stem lemma: "~um- like obraz";
    nom: _, "~a";
    gen_: "~um", "~ów";
    dat: "~um", "~om";
    ins: "~um", "~ami";
    loc: "~um", "~ach";
    voc: "~um", _;
    ),
    // Garniec: 159 words (lotniskowiec, nikiel, kasztanowiec, lodowiec, latawiec, biurowiec). Like Bębenek, except in 1 cell: voc pl.
    declension!("garniec", 159, "~ie~", [gender: MasculineInanimate], like Bębenek;
    stem lemma: "~ie~- like obraz";
    stem gen_sg: "~~- like garniec";
    voc: _, derived;
    ),
    // Dobrodziej: 153 words (boy, wij, wal, macintosh, gul, buc). Like Gospodarz, except in 1 cell: voc pl.
    declension!("dobrodziej", 153, "~", like Gospodarz;
    stem gen_sg: "~- like garniec";
    voc: _, derived;
    ),
    // Radny: 150 words (ty, czarny, srebrny, szczepowy, zły, gruby).
    declension!("radny", 150, "~y", [gender: MasculinePersonal];
    stem lemma: "~- like radny";
    stem gen_sg: "~- like radny";
    voc: _, derived;
    ),
    // Patron: 146 words (car, boss, rom, baron, earl, chan). Like Baran, except in 1 cell: voc pl.
    declension!("patron", 146, "~", [gender: MasculinePersonal], like Baran;
    stem gen_sg: "~- like patron";
    voc: _, derived;
    ),
    // Rodzaj: 142 words (haj, lunch, weltschmerz, stretch, pic, raj). Like Panel, except in 1 cell: gen pl.
    declension!("rodzaj", 142, "~", [gender: MasculineInanimate], like Panel;
    gen_: _, "~ów";
    ),
    // Pedant: 139 words (pedant, adherent, facet, got, pilot, protestant). Like Sas with `ˇ` after each pattern.
    declension!("pedant", 139, "~ˇ", [gender: MasculinePersonal], like Sas with "ˇ";
    ),
    // Stara: 136 words (rzeczpospolita, stara, stała, badana, pochodna, supernowa).
    declension!("stara", 136, "~a", [gender: Feminine];
    stem gen_sg: "~- like stara";
    nom: "~a", _;
    acc: "~ą", _;
    voc: _, derived;
    ),
    // Figura: 135 words (podłoga, manga, omega, fuga, toga, saga). Like Forma, except in 2 cells: dat sg, loc sg.
    declension!("figura", 135, "~a", [gender: Feminine], like Forma;
    dat: "~ze", _;
    loc: "~ze", _;
    ),
    // Chrystusowiec: 133 words (chłopiec, niemiec, sportowiec, kieszonkowiec, naukowiec, głupiec). Like Garniec, except in 2 cells: acc sg, voc pl.
    declension!("chrystusowiec", 133, "~ie~", [gender: MasculinePersonal], like Garniec;
    stem gen_sg: "~~- like chłopiec";
    acc: "~~a", _;
    voc: _, derived;
    ),
    // Braha: 126 words (mucha, marcha, pacha, locha, synekdocha, ropucha).
    declension!("braha", 126, "~ha", [gender: Feminine];
    stem lemma: "~h- like babka";
    stem gen_sg: "~- like braha";
    voc: _, derived;
    ),
    // Gorzowianin: 123 words (rosjanin, kosowianin, germanin, muzułmanin, rzymianin, wegetarianin).
    declension!("gorzowianin", 123, "~in", [gender: MasculinePersonal];
    stem lemma: "~in- like gospodarz";
    nom: _, "~ie";
    gen_: "~ina", "~";
    dat: "~inowi", "~om";
    ins: "~inem", "~ami";
    loc: "~inie", "~ach";
    voc: "~inie", _;
    ),
    // Gardło: 110 words (liczydło, źródło, mydło, skrzydło, światło, abecadło).
    declension!("gardło", 110, "~ło", [gender: Neuter];
    stem lemma: "~ło- like obraz";
    nom: _, "~ła";
    gen_: "~ła", "~eł";
    dat: "~łu", "~łom";
    ins: "~łem", "~łami";
    loc: "~le", "~łach";
    voc: "~ło", _;
    ),
    // Agent: 109 words (bękart, archont, dewiant, koalicjant, familiant, dyletant).
    declension!("agent", 109, "~t", [gender: MasculinePersonal];
    stem lemma: "~t- like gospodarz";
    nom: _, "~ci";
    gen_: "~ta", "~tów";
    dat: "~towi", "~tom";
    ins: "~tem", "~tami";
    loc: "~cie", "~tach";
    voc: "~cie", _;
    ),
    // Świadek: 103 words (bratanek, dziadek, stryjek, wujek, potomek, przodek). Like Baranek, except in 1 cell: nom pl.
    declension!("świadek", 103, "~e~", [gender: MasculinePersonal], like Baranek;
    nom: _, "~~owie";
    ),
    // Wybór: 101 words (mór, sól, wieczór, bór, lód, roztwór).
    declension!("wybór", 101, "~ó~", [gender: MasculineInanimate];
    stem lemma: "~ó~- like obraz";
    stem gen_sg: "~o~- like wybór";
    voc: _, derived;
    ),
    // Ksieni: 96 words (sprzedawczyni, dawczyni, bogini, dozorczyni, morderczyni, zdrajczyni).
    declension!("ksieni", 96, "~ni", [gender: Feminine];
    nom: "~ni", "~nie";
    gen_: "~ni", "~ń";
    dat: "~ni", "~niom";
    acc: "~nię", _;
    ins: "~nią", "~niami";
    loc: "~ni", "~niach";
    voc: "~ni", _;
    ),
    // Moc: 93 words (dal, noc, pomoc, moc, stal, rzecz). Like Różnica, except in 1 cell: voc pl.
    declension!("moc", 93, "~", [gender: Feminine], like Różnica;
    stem lemma: "~- like obraz";
    stem gen_sg: "~- like moc";
    voc: _, derived;
    ),
    // Bykowiec: 90 words (kręgowiec, leniwiec, samiec, jeżowiec, browiec, wierzchowiec). Like Garniec, except in 2 cells: acc sg, voc pl.
    declension!("bykowiec", 90, "~ie~", [gender: MasculineAnimate], like Garniec;
    stem gen_sg: "~~- like bykowiec";
    acc: "~~a", _;
    voc: _, derived;
    ),
    // Głowa: 90 words (krowa, siostra, woda, koza, brzoza, środa).
    declension!("głowa", 90, "~o~a", [gender: Feminine];
    stem lemma: "~o~- like babka";
    nom: _, "~o~y";
    gen_: "~o~y", "~ó~";
    dat: "~o~ie", "~o~om";
    ins: "~o~ą", "~o~ami";
    loc: "~o~ie", "~o~ach";
    voc: "~o~o", _;
    ),
    // Gody: 87 words (my, ony, derby, wy, alimenty, szachy). Like Obraz, except in 7 cells: nom sg, gen sg, dat sg, acc sg, ins sg, loc sg, ….
    declension!("gody", 87, "~y", like Obraz;
    nom: "~y", _;
    gen_: derived, _;
    dat: derived, _;
    acc: derived, _;
    ins: derived, _;
    loc: derived, _;
    voc: derived, _;
    ),
    // Animusz: 86 words (jidysz, lesz, mulcz, deszcz, busz, sojusz). Like Klucz, except in 1 cell: gen sg.
    declension!("animusz", 86, "~", [gender: MasculineInanimate], like Klucz;
    gen_: "~u", _;
    ),
    // Blizna: 85 words (mężczyzna, trucizna, płaszczyzna, staropolszczyzna, babizna, podobizna).
    declension!("blizna", 85, "~z~a", [gender: Feminine];
    stem lemma: "~z~- like babka";
    nom: _, "~z~y";
    gen_: "~z~y", "~z~";
    dat: "~ź~ie", "~z~om";
    ins: "~z~ą", "~z~ami";
    loc: "~ź~ie", "~z~ach";
    voc: "~z~o", _;
    ),
    // Teatr: 84 words (loch, parch, mach, strach, cech, puch). Like Obraz, except in 1 cell: voc pl.
    declension!("teatr", 84, "~", [gender: MasculineInanimate], like Obraz;
    stem gen_sg: "~- like wybór";
    voc: _, derived;
    ),
    // Strateg: 78 words (paleontolog, geolog, zoolog, biolog, chirurg, archeolog).
    declension!("strateg", 78, "~g", [gender: MasculinePersonal];
    stem lemma: "~g- like gospodarz";
    nom: _, "~dzy|~gowie";
    gen_: "~ga", "~gów";
    dat: "~gowi", "~gom";
    ins: "~giem", "~gami";
    loc: "~gu", "~gach";
    voc: "~gu", _;
    ),
    // Live: 74 words (abdest, most, list, house, live, test). Like Obraz with `ˇ` after each pattern.
    declension!("live", 74, "~ˇ", [gender: MasculineInanimate], like Obraz with "ˇ";
    ),
    // Pytel: 73 words (diesel, prequel, sequel, mendel, axel, nobel). Like Bębenek, except in 3 cells: nom pl, gen pl, ins sg.
    declension!("pytel", 73, "~e~", [gender: MasculineInanimate], like Bębenek;
    nom: _, "~~e";
    gen_: _, "~~i";
    ins: "~~em", _;
    ),
    // Bożę: 69 words (cielę, zwierzę, jagnię, niemowlę, szczenię, pisklę).
    declension!("bożę", 69, "~ę", [gender: Neuter];
    stem lemma: "~ę- like obraz";
    nom: _, "~ęta";
    gen_: "~ęcia", "~ąt";
    dat: "~ęciu", "~ętom";
    ins: "~ęciem", "~ętami";
    loc: "~ęciu", "~ętach";
    voc: "~ę", _;
    ),
    // Jaszczur: 64 words (brach, moch, duch, karaluch, gach, pilch). Like Dyrektor, except in 1 cell: nom pl.
    declension!("jaszczur", 64, "~", like Dyrektor;
    nom: _, "~y";
    ),
    // Szaleniec: 64 words (goniec, posłaniec, wybraniec, japoniec, skazaniec, szaleniec).
    declension!("szaleniec", 64, "~nie~", [gender: MasculinePersonal];
    stem gen_sg: "~ń~- like chłopiec";
    nom: "~nie~", _;
    acc: "~ń~a", _;
    voc: _, derived;
    ),
    // Robot: 63 words (robot, fart, but, grapefruit, bat, pet). Like Nos with `ˇ` after each pattern.
    declension!("robot", 63, "~ˇ", like Nos with "ˇ";
    ),
    // Bot: 62 words (bot, wombat, fit, set, shot, croissant). Like Baran with `ˇ` after each pattern.
    declension!("bot", 62, "~ˇ", like Baran with "ˇ";
    ),
    // Aerya: 59 words (quenya, partya, historya, abjuracya, abdykacya, ablucya). Like Linia, except in 1 cell: gen pl.
    declension!("aerya", 59, "~a", [gender: Feminine], like Linia;
    gen_: _, "~j";
    ),
    // Porękawiczne: 59 words (polski, ruski, dane, nic, ktoś, holenderski).
    declension!("porękawiczne", 59, "~";
    stem lemma: "~- like obraz";
    nom: _, "~e";
    gen_: "~ego", "~ch";
    dat: "~emu", "~m";
    ins: "~m", "~mi";
    loc: "~m", "~ch";
    voc: "~", _;
    ),
    // Dudy: 55 words (nary, mary, imieniny, urodziny, rajstopy, dudy). Like Gody, except in 1 cell: voc pl.
    declension!("dudy", 55, "~y", [gender: Feminine], like Gody;
    stem gen_sg: "~- like dudy";
    voc: _, derived;
    ),
    // Piec: 53 words (maj, falafel, grill, lej, spray, piec). Like Klucz, except in 1 cell: voc pl.
    declension!("piec", 53, "~", [gender: MasculineInanimate], like Klucz;
    stem gen_sg: "~- like garniec";
    voc: _, derived;
    ),
    // Koniec: 51 words (koniec, taniec, kaganiec, trawieniec, karbieniec, pszeniec). Like Szaleniec, except in 2 cells: acc sg, voc pl.
    declension!("koniec", 51, "~nie~", [gender: MasculineInanimate], like Szaleniec;
    stem gen_sg: "~ń~- like garniec";
    acc: "~nie~", _;
    voc: _, derived;
    ),
    // Sanki: 49 words (oni, nożyczki, sanki, spodenki, rzutki, kąpielówki).
    declension!("sanki", 49, "~~i", [gender: Feminine];
    nom: "~~i", "~~i";
    gen_: _, "~e~";
    dat: _, "~~om";
    ins: _, "~~ami";
    loc: _, "~~ach";
    ),
    // Przestrzeń: 48 words (broń, jesień, zieleń, otchłań, czerń, czerwień). Like Ksieni, except in 1 cell: gen pl.
    declension!("przestrzeń", 48, "~ń", [gender: Feminine], like Ksieni;
    stem lemma: "~ń- like obraz";
    gen_: _, "~ni";
    ),
    // Obóz: 48 words (obóz, cudzysłów, sposób, źródłosłów, wąwóz, bób). Like Wybór, except in 1 cell: voc pl.
    declension!("obóz", 48, "~ó~", [gender: MasculineInanimate], like Wybór;
    stem gen_sg: "~o~- like obraz";
    voc: _, derived;
    ),
    // Grzebień: 47 words (jęczmień, grzebień, korzeń, kamień, promień, wapń). Like Przestrzeń, except in 1 cell: voc pl.
    declension!("grzebień", 47, "~ń", [gender: MasculineInanimate], like Przestrzeń;
    stem gen_sg: "~ni- like grzebień";
    voc: _, derived;
    ),
    // Preliminaria: 45 words (media, regalia, militaria, studia, multimedia, realia). Like Gody, except in 2 cells: nom sg, voc pl.
    declension!("preliminaria", 45, "~a", [gender: Neuter], like Gody;
    stem gen_sg: "~- like preliminaria";
    nom: "~a", _;
    voc: _, derived;
    ),
    // Neofita: 45 words (tata, kosmita, nekromanta, katecheta, najmita, wierszokleta). Like Agent, except in 4 cells: gen sg, dat sg, ins sg, voc sg.
    declension!("neofita", 45, "~ta", like Agent;
    stem lemma: "~t- like babka";
    gen_: "~ty", _;
    dat: "~cie", _;
    ins: "~tą", _;
    voc: "~to", _;
    ),
    // Stosunki: 42 words (souvlaki, tzatziki, korki, stringi, dzięki, siki). Like Gody, except in 2 cells: nom sg, nom pl.
    declension!("stosunki", 42, "~i", like Gody;
    nom: "~i", "~i";
    ),
    // Powód: 42 words (przychód, dochód, bród, samochód, miód, zawód). Like Wybór, except in 2 cells: loc sg, voc sg.
    declension!("powód", 42, "~ó~", [gender: MasculineInanimate], like Wybór;
    loc: "~o~zie", _;
    voc: "~o~zie", _;
    ),
    // Król: 38 words (crush, syn, squash, eunuch, coach, sikh). Like Dobrodziej, except in 1 cell: voc pl.
    declension!("król", 38, "~", [gender: MasculinePersonal], like Dobrodziej;
    stem gen_sg: "~- like król";
    voc: _, derived;
    ),
    // Pokój: 37 words (napój, pokój, obój, spokój, kolcowój, przekrój).
    declension!("pokój", 37, "~ój", [gender: MasculineInanimate];
    stem lemma: "~ój- like obraz";
    stem gen_sg: "~o- like pokój";
    voc: _, derived;
    ),
    // Bóbr: 37 words (bóbr, sokół, myszołów, rybołów, szablodziób, mól). Like Obóz, except in 2 cells: gen sg, acc sg.
    declension!("bóbr", 37, "~ó~", like Obóz;
    gen_: "~o~a", _;
    acc: "~o~a", _;
    ),
    // Wojna: 36 words (kurwa, pochwa, bitwa, podeszwa, wojna, wełna). Like Jabłko, except in 5 cells: nom pl, gen sg, dat sg, ins sg, loc sg.
    declension!("wojna", 36, "~~a", [gender: Feminine], like Jabłko;
    stem lemma: "~~- like babka";
    nom: _, "~~y";
    gen_: "~~y", _;
    dat: "~~ie", _;
    ins: "~~ą", _;
    loc: "~~ie", _;
    ),
    // Jeleń: 35 words (jeleń, leń, okoń, gryzoń, drań, żubroń). Like Grzebień, except in 1 cell: acc sg.
    declension!("jeleń", 35, "~ń", like Grzebień;
    acc: "~nia", _;
    ),
    // Postać: 35 words (postać, brać, paproć, przepaść, płoć, pieczęć). Like Sieć, except in 1 cell: voc pl.
    declension!("postać", 35, "~ć", [gender: Feminine], like Sieć;
    stem gen_sg: "~ci- like przestrzeń";
    voc: _, derived;
    ),
    // Peryferie: 34 words (puzzle, beagle, wakacje, ferie, skrzypce, manele). Like Gody, except in 3 cells: nom sg, nom pl, gen pl.
    declension!("peryferie", 34, "~e", like Gody;
    nom: "~e", "~e";
    gen_: _, "~i";
    ),
    // Funt: 33 words (wełnolot, łat, liściolot, szarpidrut, czyścibut, prokariont). Like Agent, except in 1 cell: nom pl.
    declension!("funt", 33, "~t", like Agent;
    nom: _, "~ty";
    ),
    // Kufer: 32 words (cylinder, tender, aster, meander, plaster, blister). Like Chrystusowiec, except in 1 cell: loc sg.
    declension!("kufer", 32, "~e~", like Chrystusowiec;
    stem lemma: "~e~- like obraz";
    loc: "~~ze", _;
    ),
    // Nadzieja: 31 words (rakija, onomatopeja, boja, almeja, nadzieja, leja).
    declension!("nadzieja", 31, "~ja", [gender: Feminine];
    stem lemma: "~j- like babka";
    nom: _, "~je";
    gen_: "~i", "~i";
    dat: "~i", "~jom";
    ins: "~ją", "~jami";
    loc: "~i", "~jach";
    voc: "~jo", _;
    ),
    // Lis: 31 words (gnat, golem, lis, ocelot, mutant, jen). Like Baran, except in 1 cell: voc pl.
    declension!("lis", 31, "~", [gender: MasculinePersonal], like Baran;
    stem gen_sg: "~- like lis";
    voc: _, derived;
    ),
    // Łańcuch: 31 words (dom, chuch, kuch, brzuch, orzech, łańcuch). Like Piec, except in 1 cell: nom pl.
    declension!("łańcuch", 31, "~", [gender: MasculineInanimate], like Piec;
    nom: _, "~y";
    ),
    // Robak: 30 words (byk, pstrąg, tuńczyk, kurczak, robak, szczupak). Like Wilk, except in 1 cell: voc pl.
    declension!("robak", 30, "~", like Wilk;
    stem gen_sg: "~- like robak";
    voc: _, derived;
    ),
    // Przechera: 29 words (hera, pediatra, geriatra, geometra, foniatra, psychiatra). Like Figura, except in 2 cells: nom pl, gen pl.
    declension!("przechera", 29, "~a", like Figura;
    nom: _, "~zy";
    gen_: _, "~ów";
    ),
    // Szyja: 28 words (aleja, baja, faja, szyja, żmija, leluja). Like Nadzieja, except in 1 cell: gen pl.
    declension!("szyja", 28, "~ja", [gender: Feminine], like Nadzieja;
    gen_: _, "~j";
    ),
    // Paliwoda: 28 words (casanova, nuda, fujara, frajda, gamajda, kutwa). Like Forma, except in 1 cell: gen pl.
    declension!("paliwoda", 28, "~a", like Forma;
    gen_: _, "~ów";
    ),
    // Figiel: 27 words (cyngiel, węgiel, bajgiel, cugiel, dekiel, kręgiel). Like Garniec, except in 1 cell: gen pl.
    declension!("figiel", 27, "~ie~", [gender: MasculineInanimate], like Garniec;
    gen_: _, "~~i";
    ),
    // Palec: 27 words (widelec, palec, zawilec, hamulec, walec, kolec). Like Pytel, except in 1 cell: voc pl.
    declension!("palec", 27, "~e~", [gender: MasculineInanimate], like Pytel;
    stem gen_sg: "~~- like garniec";
    voc: _, derived;
    ),
    // Swak: 26 words (bask, geek, mag, berserk, belg, demagog). Like Wilk, except in 1 cell: nom pl.
    declension!("swak", 26, "~", [gender: MasculinePersonal], like Wilk;
    nom: _, "~owie";
    ),
    // Serce: 25 words (słońce, serce, miejsce, zdrowie, wzgórze, bożyszcze). Like Powietrze, except in 1 cell: gen pl.
    declension!("serce", 25, "~e", [gender: Neuter], like Powietrze;
    gen_: _, "~";
    ),
    // Raróg: 25 words (stawonóg, minóg, czworonóg, widłoróg, raróg, jednoróg). Like Bóbr, except in 1 cell: voc pl.
    declension!("raróg", 25, "~ó~", [gender: MasculineAnimate], like Bóbr;
    stem gen_sg: "~o~- like robak";
    voc: _, derived;
    ),
    // Czerwoniec: 24 words (rożeniec, zaskroniec, dzwoniec, płaziniec, żeniec, chowaniec). Like Koniec, except in 2 cells: acc sg, voc pl.
    declension!("czerwoniec", 24, "~nie~", like Koniec;
    stem gen_sg: "~ń~- like bykowiec";
    acc: "~ń~a", _;
    voc: _, derived;
    ),
    // Zrąb: 24 words (ząb, rząd, urząd, błąd, dąb, jarząb).
    declension!("zrąb", 24, "~ą~";
    stem lemma: "~ą~- like obraz";
    stem gen_sg: "~ę~- like obraz";
    voc: _, derived;
    ),
    // Panna: 24 words (panna, iskra, gra, kra, trumna, podagra). Like Wojna, except in 1 cell: gen pl.
    declension!("panna", 24, "~~a", [gender: Feminine], like Wojna;
    gen_: _, "~ie~";
    ),
    // Krosta: 23 words (pasta, lista, fiesta, glista, riposta, kasta). Like Forma with `ˇ` after each pattern.
    declension!("krosta", 23, "~aˇ", [gender: Feminine], like Forma with "ˇ";
    ),
    // Dół: 21 words (stół, wół, dół, bawół, szczwół, rosół).
    declension!("dół", 21, "~ół";
    stem lemma: "~ół- like obraz";
    stem gen_sg: "~o- like dół";
    voc: _, derived;
    ),
    // Generał: 21 words (kardynał, generał, apostoł, admirał, wił, mongoł). Like Gardło, except in 4 cells: nom pl, gen pl, dat sg, voc sg.
    declension!("generał", 21, "~ł", [gender: MasculinePersonal], like Gardło;
    stem lemma: "~ł- like gospodarz";
    nom: _, "~łowie";
    gen_: _, "~łów";
    dat: "~łowi", _;
    voc: "~le", _;
    ),
    // Kąt: 21 words (tarot, terabajt, nawrot, gokart, klamot, papilot). Like Funt, except in 1 cell: acc sg.
    declension!("kąt", 21, "~t", [gender: MasculineInanimate], like Funt;
    acc: "~t", _;
    ),
    // Próg: 20 words (bróg, twaróg, róg, nałóg, głóg, próg). Like Raróg, except in 3 cells: gen sg, acc sg, acc pl.
    declension!("próg", 20, "~ó~", [gender: MasculineInanimate], like Raróg;
    gen_: "~o~u", _;
    acc: "~ó~", derived;
    ),
    // Wróbel: 20 words (singel, pudel, wróbel, puzzel, rubel, kumpel). Like Pytel, except in 1 cell: acc sg.
    declension!("wróbel", 20, "~e~", like Pytel;
    acc: "~~a", _;
    ),
    // Mołojec: 19 words (strzelec, bywalec, mołojec, malec, golec, tubylec). Like Baranek, except in 2 cells: nom pl, ins sg.
    declension!("mołojec", 19, "~e~", [gender: MasculinePersonal], like Baranek;
    nom: _, "~~y";
    ins: "~~em", _;
    ),
    // Wicher: 19 words (koper, sen, ester, alabaster, kaliber, bober). Like Kufer, except in 1 cell: voc pl.
    declension!("wicher", 19, "~e~", [gender: MasculineInanimate], like Kufer;
    stem gen_sg: "~~- like wybór";
    voc: _, derived;
    ),
    // Warchoł: 18 words (dzięcioł, kwiczoł, warchoł, konował, matoł, wszoł). Like Generał, except in 1 cell: nom pl.
    declension!("warchoł", 18, "~ł", like Generał;
    nom: _, "~ły";
    ),
    // Niemowa: 18 words (abuna, dewa, budda, satrapa, nomada, wojewoda). Like Paliwoda, except in 1 cell: nom pl.
    declension!("niemowa", 18, "~a", like Paliwoda;
    nom: _, "~owie";
    ),
    // Złe: 17 words (dobre, złe, pieczyste, babkowate, baldaszkowate, bananowate). Like Radny, except in 2 cells: nom pl, voc sg.
    declension!("złe", 17, "~e", [gender: Neuter], like Radny;
    stem lemma: "~e- like obraz";
    nom: _, "~e";
    voc: "~e", _;
    ),
    // Piętro: 17 words (bistro, metro, srebro, lustro, wiadro, jądro). Like Jabłko, except in 2 cells: ins sg, loc sg.
    declension!("piętro", 17, "~~o", [gender: Neuter], like Jabłko;
    ins: "~~em", _;
    loc: "~~ze", _;
    ),
    // Luty: 17 words (prosty, dobry, pierwszy, luty, wewnętrzny, czwarty). Like Radny, except in 2 cells: nom pl, acc sg.
    declension!("luty", 17, "~y", [gender: MasculineInanimate], like Radny;
    nom: _, "~e";
    acc: "~y", _;
    ),
    // Ziarno: 17 words (dno, jarzmo, księstwo, cesarstwo, paserstwo, ziarno). Like Piętro, except in 1 cell: loc sg.
    declension!("ziarno", 17, "~~o", [gender: Neuter], like Piętro;
    loc: "~~ie", _;
    ),
    // Rezonans: 16 words (glans, romans, seans, rezonans, lans, anons). Like Obraz, except in 1 cell: nom pl.
    declension!("rezonans", 16, "~", [gender: MasculineInanimate], like Obraz;
    nom: _, "~e";
    ),
    // Rozgrywający: 16 words (przewodniczący, budowniczy, służący, potrzebujący, wierzący, początkujący). Like Radny, except in 1 cell: nom pl.
    declension!("rozgrywający", 16, "~y", [gender: MasculinePersonal], like Radny;
    nom: _, "~y";
    ),
    // Rzeź: 16 words (piędź, czeladź, rzeź, krawędź, żerdź, kadź).
    declension!("rzeź", 16, "~ź", [gender: Feminine];
    stem lemma: "~ź- like obraz";
    stem gen_sg: "~zi- like przestrzeń";
    voc: _, derived;
    ),
    // Hycel: 16 words (koziorożec, jednorożec, pierdolec, głuszec, dolec, jelec). Like Palec, except in 1 cell: acc sg.
    declension!("hycel", 16, "~e~", like Palec;
    acc: "~~a", _;
    ),
    // Grodza: 15 words (pomarańcza, szarańcza, olsza, sadza, msza, mysza). Like Moc with `` after each pattern (`a` after ~), except in 2 cells: acc sg, voc sg.
    declension!("grodza", 15, "~a", [gender: Feminine], like Moc with "", "a" after "~";
    acc: "~ę", _;
    voc: "~o", _;
    ),
    // Łoś: 15 words (karaś, piękniś, żonkoś, trefniś, obwieś, truś).
    declension!("łoś", 15, "~ś";
    stem gen_sg: "~si- like grzebień";
    nom: "~ś", _;
    acc: "~sia", _;
    voc: _, derived;
    ),
    // Foryś: 14 words (laluś, goguś, strojniś, harnaś, modniś, kituś). Like Łoś, except in 1 cell: voc pl.
    declension!("foryś", 14, "~ś", like Łoś;
    stem gen_sg: "~si- like garniec";
    voc: _, derived;
    ),
    // Kochanieńki: 14 words (bliski, dziki, ciekawski, nowobogacki, skośnooki, leworęki).
    declension!("kochanieńki", 14, "~ki", [gender: MasculinePersonal];
    nom: "~ki", "~cy";
    gen_: "~kiego", "~kich";
    dat: "~kiemu", "~kim";
    acc: "~kiego", _;
    ins: "~kim", "~kimi";
    loc: "~kim", "~kich";
    voc: "~ki", _;
    ),
    // Kupiec: 14 words (cudzoziemiec, skąpiec, krawiec, filmowiec, portowiec, kupiec). Like Chrystusowiec, except in 1 cell: voc sg.
    declension!("kupiec", 14, "~ie~", [gender: MasculinePersonal], like Chrystusowiec;
    voc: "~~u|~~ze", _;
    ),
    // Szefowa: 14 words (królowa, teściowa, bratowa, synowa, krawcowa, księgowa). Like Stara, except in 1 cell: voc sg.
    declension!("szefowa", 14, "~a", [gender: Feminine], like Stara;
    voc: "~o", _;
    ),
    // Krew: 14 words (krew, marchew, jątrew, kotew, konew, mątew).
    declension!("krew", 14, "~e~", [gender: Feminine];
    stem lemma: "~e~- like obraz";
    stem gen_sg: "~~i- like przestrzeń";
    voc: _, derived;
    ),
    // Oskarżony: 14 words (szalony, uczony, wtajemniczony, oskarżony, przełożony, zaginiony).
    declension!("oskarżony", 14, "~o~y", [gender: MasculinePersonal];
    stem lemma: "~o~- like radny";
    nom: _, "~e~i";
    gen_: "~o~ego", "~o~ych";
    dat: "~o~emu", "~o~ym";
    ins: "~o~ym", "~o~ymi";
    loc: "~o~ym", "~o~ych";
    voc: "~o~y", _;
    ),
    // Żigolo: 14 words (apollo, kolo, gigolo, gogo, prezio, syncio). Like Król with `` after each pattern (`o` after ~).
    declension!("żigolo", 14, "~o", [gender: MasculinePersonal], like Król with "", "o" after "~";
    ),
    // Gps: 14 words (led, gps, vhs, suv, vat, af).
    declension!("gps", 14, "~", [gender: MasculineInanimate];
    stem lemma: "~- like obraz";
    stem gen_sg: "~-- like obraz";
    voc: _, derived;
    ),
    // Noga: 14 words (noga, stonoga, ostroga, hulajnoga, pożoga, przestroga).
    declension!("noga", 14, "~oga", [gender: Feminine];
    stem lemma: "~og- like babka";
    nom: _, "~ogi";
    gen_: "~ogi", "~óg";
    dat: "~odze", "~ogom";
    ins: "~ogą", "~ogami";
    loc: "~odze", "~ogach";
    voc: "~ogo", _;
    ),
    // Rajca: 13 words (baca, męczydusza, jęczydusza, radca, maharadża, radża). Like Biorca, except in 1 cell: nom pl.
    declension!("rajca", 13, "~a", [gender: MasculinePersonal], like Biorca;
    nom: _, "~owie";
    ),
    // Dynia: 13 words (kania, dynia, kopalnia, drukarnia, brzoskwinia, świnia). Like Ksieni, except in 1 cell: voc sg.
    declension!("dynia", 13, "~nia", [gender: Feminine], like Ksieni;
    stem lemma: "~ni- like babka";
    voc: "~nio", _;
    ),
    // Chorągiew: 13 words (rzodkiew, brukiew, cerkiew, chorągiew, łagiew, stągiew).
    declension!("chorągiew", 13, "~~ew", [gender: Feminine];
    stem lemma: "~~ew- like obraz";
    stem gen_sg: "~w~- like przestrzeń";
    voc: _, derived;
    ),
    // Zjazd: 13 words (zajazd, pojazd, wjazd, zjazd, podjazd, najazd).
    declension!("zjazd", 13, "~az~", [gender: MasculineInanimate];
    stem lemma: "~az~- like obraz";
    nom: _, "~az~y";
    gen_: "~az~u", "~az~ów";
    dat: "~az~owi", "~az~om";
    ins: "~az~em", "~az~ami";
    loc: "~eź~zie", "~az~ach";
    voc: "~eź~zie", _;
    ),
    // Mamusia: 13 words (mamusia, córusia, szwaczusia, wnusia, kaczusia, żartownisia). Like Łoś, except in 5 cells: gen sg, gen pl, dat sg, ins sg, loc sg.
    declension!("mamusia", 13, "~sia", [gender: Feminine], like Łoś;
    stem lemma: "~si- like babka";
    gen_: "~si", "~ś";
    dat: "~si", _;
    ins: "~sią", _;
    loc: "~si", _;
    ),
    // Pauper: 13 words (minister, pauper, kaper, poseł, błazen, wiceminister). Like Kufer, except in 2 cells: nom pl, acc sg.
    declension!("pauper", 13, "~e~", [gender: MasculinePersonal], like Kufer;
    nom: _, "~~owie|~~zy";
    acc: "~~a", _;
    ),
    // Bliźni: 13 words (paparazzi, mufti, niemiecki, pełnoletni, ubogi, bliźni). Like Porękawiczne, except in 2 cells: nom pl, acc sg.
    declension!("bliźni", 13, "~", like Porękawiczne;
    nom: _, "~";
    acc: "~ego", _;
    ),
    // Studio: 12 words (radio, trio, adagio, studio, patio, polio). Like Piec with `` after each pattern (`o` after ~), except in 3 cells: nom pl, dat sg, voc sg.
    declension!("studio", 12, "~o", [gender: Neuter], like Piec with "", "o" after "~";
    nom: _, "~a";
    dat: "~u", _;
    voc: "~o", _;
    ),
    // Mały: 12 words (złoty, zielony, mały, gniady, strzemienny, schabowy). Like Radny, except in 2 cells: nom pl, acc pl.
    declension!("mały", 12, "~y", like Radny;
    nom: _, "~e";
    acc: _, "~e";
    ),
    // Okno: 12 words (okno, bagno, zimno, drewno, piękno, ścięgno). Like Ziarno, except in 1 cell: gen pl.
    declension!("okno", 12, "~~o", [gender: Neuter], like Ziarno;
    gen_: _, "~ie~";
    ),
    // Ramię: 12 words (imię, ramię, siemię, plemię, strzemię, wymię).
    declension!("ramię", 12, "~ę", [gender: Neuter];
    stem lemma: "~ę- like obraz";
    nom: _, "~ona";
    gen_: "~enia", "~on";
    dat: "~eniu", "~onom";
    ins: "~eniem", "~onami";
    loc: "~eniu", "~onach";
    voc: "~ę", _;
    ),
    // Bańka: 12 words (bańka, mańka, opieńka, córeńka, babuleńka, rybeńka).
    declension!("bańka", 12, "~ńka", [gender: Feminine];
    stem lemma: "~ńk- like babka";
    nom: _, "~ńki";
    gen_: "~ńki", "~niek";
    dat: "~ńce", "~ńkom";
    ins: "~ńką", "~ńkami";
    loc: "~ńce", "~ńkach";
    voc: "~ńko", _;
    ),
    // Nożyce: 11 words (spodnie, grzybienie, grabie, konopie, pomyje, nożyce). Like Peryferie, except in 1 cell: gen pl.
    declension!("nożyce", 11, "~e", like Peryferie;
    gen_: _, "~";
    ),
    // Odpowiedź: 11 words (odpowiedź, miedź, spowiedź, podpowiedź, zapowiedź, więź). Like Rzeź, except in 1 cell: nom pl.
    declension!("odpowiedź", 11, "~ź", [gender: Feminine], like Rzeź;
    nom: _, "~zi";
    ),
    // Łowczy: 11 words (motorniczy, krojczy, łowczy, leśniczy, podchorąży, koniuszy). Like Radny, except in 1 cell: nom pl.
    declension!("łowczy", 11, "~y", [gender: MasculinePersonal], like Radny;
    nom: _, "~owie";
    ),
    // Łosoś: 11 words (łosoś, łoś, struś, ryś, kapuś, dzidziuś). Like Gospodarz with `ˇ` after each pattern, except in 1 cell: gen pl.
    declension!("łosoś", 11, "~ˇ", like Gospodarz with "ˇ";
    gen_: _, "~iˇ";
    ),
    // Giez: 11 words (pies, owies, kieł, węgier, węgieł, giez). Like Chrystusowiec, except in 2 cells: loc sg, voc sg.
    declension!("giez", 11, "~ie~", like Chrystusowiec;
    loc: "~~ie", _;
    voc: "~~ie", _;
    ),
    // Kiła: 10 words (popijała, gaduła, jąkała, świszczypała, bajduła, bazgrała). Like Warchoł, except in 4 cells: gen sg, dat sg, ins sg, voc sg.
    declension!("kiła", 10, "~ła", [gender: MasculinePersonal], like Warchoł;
    stem lemma: "~ł- like babka";
    gen_: "~ły", _;
    dat: "~le", _;
    ins: "~łą", _;
    voc: "~ło", _;
    ),
    // Żółw: 10 words (paw, drop, karp, żółw, żuraw, czerw).
    declension!("żółw", 10, "~";
    stem gen_sg: "~i- like grzebień";
    nom: "~", _;
    acc: "~ia", _;
    voc: _, derived;
    ),
    // Władyka: 10 words (judoka, mangaka, karateka, dżudoka, jebaka, kaleka). Like Babka, except in 2 cells: nom pl, gen pl.
    declension!("władyka", 10, "~ka", [gender: MasculinePersonal], like Babka;
    nom: _, "~cy";
    gen_: _, "~ków";
    ),
    // Nieumarły: 10 words (nieumarły, były, biegły, zmarły, umarły, ocalały).
    declension!("nieumarły", 10, "~ły", [gender: MasculinePersonal];
    stem lemma: "~ł- like radny";
    nom: _, "~li";
    gen_: "~łego", "~łych";
    dat: "~łemu", "~łym";
    ins: "~łym", "~łymi";
    loc: "~łym", "~łych";
    voc: "~ły", _;
    ),
    // Łazęga: 10 words (auriga, aga, niedołęga, powsinoga, łazęga, pleciuga).
    declension!("łazęga", 10, "~ga", [gender: MasculinePersonal];
    stem lemma: "~g- like babka";
    nom: _, "~gi";
    gen_: "~gi", "~gów";
    dat: "~dze", "~gom";
    ins: "~gą", "~gami";
    loc: "~dze", "~gach";
    voc: "~go", _;
    ),
    // Krąg: 10 words (gołąb, jastrząb, krąg, okrąg, widnokrąg, ląg). Like Zrąb, except in 4 cells: nom pl, ins sg, loc sg, voc sg.
    declension!("krąg", 10, "~ą~", like Zrąb;
    nom: _, "~ę~i";
    ins: "~ę~iem", _;
    loc: "~ę~u", _;
    voc: "~ę~u", _;
    ),
    // Kopeć: 10 words (płeć, kapeć, kopeć, wiecheć, papeć, urwipołeć). Like Życie, except in 1 cell: voc pl.
    declension!("kopeć", 10, "~eć", like Życie;
    stem lemma: "~eć- like obraz";
    stem gen_sg: "~ci- like grzebień";
    voc: _, derived;
    ),
    // Wiciądz: 10 words (mąż, wąż, gałąź, ksiądz, żołądź, uprząż). Like Krąg, except in 2 cells: acc sg, voc pl.
    declension!("wiciądz", 10, "~ą~", like Krąg;
    stem gen_sg: "~ę~- like garniec";
    acc: "~ę~a", _;
    voc: _, derived;
    ),
    // Hardcore: 9 words (software, hardware, abandonware, hardcore, freeware, manicure).
    declension!("hardcore", 9, "~~", [gender: MasculineInanimate];
    stem lemma: "~~- like obraz";
    stem gen_sg: "~z~- like hardcore";
    ),
    // Arbiter: 9 words (arbiter, magister, holender, fater, filister, belfer). Like Pauper, except in 1 cell: nom pl.
    declension!("arbiter", 9, "~e~", [gender: MasculinePersonal], like Pauper;
    nom: _, "~~zy";
    ),
    // Akta: 9 words (lata, niebiosa, akta, żniwa, retenta, igrzyska). Like Preliminaria, except in 1 cell: gen pl.
    declension!("akta", 9, "~a", [gender: Neuter], like Preliminaria;
    gen_: _, "~";
    ),
    // Łabędź: 9 words (łabędź, niedźwiedź, śledź, kniaź, paź, jaź). Like Rzeź, except in 2 cells: acc sg, voc pl.
    declension!("łabędź", 9, "~ź", like Rzeź;
    stem gen_sg: "~zi- like grzebień";
    acc: "~zia", _;
    voc: _, derived;
    ),
    // Sunia: 9 words (niania, babunia, mamunia, córunia, kiciunia, niunia). Like Dynia, except in 2 cells: gen pl, voc sg.
    declension!("sunia", 9, "~nia", [gender: Feminine], like Dynia;
    gen_: _, "~ń|~ni";
    voc: "~niu", _;
    ),
    // Obrót: 9 words (obrót, powrót, kołowrót, nawrót, przewrót, odwrót).
    declension!("obrót", 9, "~ót", [gender: MasculineInanimate];
    stem lemma: "~ót- like obraz";
    stem gen_sg: "~o- like obrót";
    voc: _, derived;
    ),
    // Soczeń: 9 words (styczeń, ostrożeń, bezdeń, toczeń, sworzeń, tłuczeń). Like Grzebień.
    declension!("soczeń", 9, "~eń", like Grzebień;
    stem lemma: "~eń- like obraz";
    ),
    // Kicia: 9 words (kicia, matusia, córcia, skromnisia, dzidzia, dziunia). Like Różnica, except in 4 cells: gen sg, dat sg, loc sg, voc sg.
    declension!("kicia", 9, "~a", like Różnica;
    gen_: "~", _;
    dat: "~", _;
    loc: "~", _;
    voc: "~u", _;
    ),
    // Miś: 9 words (miś, foryś, kiciuś, rabuś, głuptaś, skromniś). Like Rup with `ˇ` after each pattern.
    declension!("miś", 9, "~ˇ", like Rup with "ˇ";
    ),
    // Szkoła: 9 words (szkoła, pszczoła, stodoła, smoła, pierdoła, oskoła). Like Dół, except in 5 cells: gen sg, gen pl, dat sg, ins sg, voc sg.
    declension!("szkoła", 9, "~oła", [gender: Feminine], like Dół;
    stem lemma: "~oł- like babka";
    gen_: "~oły", "~ół";
    dat: "~ole", _;
    ins: "~ołą", _;
    voc: "~oło", _;
    ),
    // Kolugo: 9 words (lanugo, kolugo, kogucisko, aktorzysko, pijaczysko, bidaczysko). Like Język with `` after each pattern (`o` after ~), except in 3 cells: nom pl, dat sg, voc sg.
    declension!("kolugo", 9, "~o", like Język with "", "o" after "~";
    nom: _, "~a";
    dat: "~u", _;
    voc: "~o", _;
    ),
    // Bóbr2: 8 words (potwór, stwór, upiór, białopiór, głodomór, wypiór). Like Wybór, except in 2 cells: gen sg, acc sg.
    declension!("bóbr", 8, "~ó~", like Wybór;
    gen_: "~o~a", _;
    acc: "~o~a", _;
    ),
    // Kuluary: 8 words (dżinsy, kalesony, fory, legginsy, kuluary, pobory). Like Gody, except in 1 cell: acc pl.
    declension!("kuluary", 8, "~y", like Gody;
    acc: _, "~y";
    ),
    // Łaziec: 8 words (guziec, jeździec, pełziec, brodziec, łaziec, chudziec).
    declension!("łaziec", 8, "~zie~";
    stem gen_sg: "~ź~- like garniec";
    nom: "~zie~", _;
    acc: "~ź~a", _;
    voc: _, derived;
    ),
    // Andrzejki: 8 words (drzwiczki, heheszki, pierzaczki, skubaczki, obieraczki, niesnaski). Like Sanki, except in 1 cell: acc pl.
    declension!("andrzejki", 8, "~~i", like Sanki;
    acc: _, "~~i";
    ),
    // Igła: 8 words (mgła, pchła, cegła, igła, stroigła, jagła). Like Kiła, except in 1 cell: gen pl.
    declension!("igła", 8, "~ła", [gender: Feminine], like Kiła;
    gen_: _, "~ieł";
    ),
    // Kleszcz: 8 words (nietoperz, kanibal, kleszcz, przeżuwacz, torbacz, cwel). Like Gospodarz, except in 1 cell: voc pl.
    declension!("kleszcz", 8, "~", like Gospodarz;
    stem gen_sg: "~- like kleszcz";
    voc: _, derived;
    ),
    // Chudzina: 8 words (szewczyna, lekarzyna, pisarzyna, safanduła, literacina, pijaczyna). Like Forma, except in 1 cell: acc pl.
    declension!("chudzina", 8, "~a", [gender: MasculinePersonal], like Forma;
    acc: _, "~y";
    ),
    // Swat: 8 words (swat, arat, kopt, bałt, chwat, pociot). Like Patron with `ˇ` after each pattern.
    declension!("swat", 8, "~ˇ", [gender: MasculinePersonal], like Patron with "ˇ";
    ),
    // Ożóg: 8 words (nóż, pieróg, ożóg, trójnóg, dwójnóg, mórg). Like Próg, except in 1 cell: voc pl.
    declension!("ożóg", 8, "~ó~", [gender: MasculineInanimate], like Próg;
    stem gen_sg: "~o~- like język";
    voc: _, derived;
    ),
    // Ukrainiec: 8 words (siostrzeniec, słoweniec, ukrainiec, jeniec, wygnaniec, ulubieniec). Like Szaleniec, except in 1 cell: voc sg.
    declension!("ukrainiec", 8, "~nie~", like Szaleniec;
    voc: "~ń~u|~ń~ze", _;
    ),
    // Szpenio: 8 words (facio, misio, piesio, pysio, pedzio, hipcio). Like Dobrodziej with `` after each pattern (`o` after ~).
    declension!("szpenio", 8, "~o", like Dobrodziej with "", "o" after "~";
    ),
    // Szew: 8 words (bez, len, ocet, półwysep, szew, poczet). Like Wicher, except in 1 cell: voc pl.
    declension!("szew", 8, "~e~", [gender: MasculineInanimate], like Wicher;
    stem gen_sg: "~~- like obraz";
    voc: _, derived;
    ),
    // Ucho: 7 words (dobro, płuco, lico, ponczo, andrusisko, drzewsko). Like Drzewo, except in 1 cell: loc sg.
    declension!("ucho", 7, "~o", [gender: Neuter], like Drzewo;
    loc: "~u", _;
    ),
    // Drożdże: 7 words (nosze, kleszcze, grosze, haszcze, chaszcze, dźwierze). Like Peryferie, except in 1 cell: gen pl.
    declension!("drożdże", 7, "~e", like Peryferie;
    gen_: _, "~y";
    ),
    // Lelek: 7 words (lelek, kopciuszek, zimorodek, pajączek, ufoludek, wojtek). Like Baranek, except in 1 cell: voc pl.
    declension!("lelek", 7, "~e~", like Baranek;
    stem gen_sg: "~~- like robak";
    voc: _, derived;
    ),
    // Sypialny: 7 words (ręczny, karny, dostateczny, celujący, niedostateczny, dopuszczający). Like Luty, except in 1 cell: acc pl.
    declension!("sypialny", 7, "~y", [gender: MasculinePersonal], like Luty;
    acc: _, "~e";
    ),
    // Gusła: 7 words (uszka, latka, żarna, drwa, gusła, patrzydła). Like Sanki, except in 2 cells: nom sg, nom pl.
    declension!("gusła", 7, "~~a", [gender: Neuter], like Sanki;
    nom: "~~a", "~~a";
    ),
    // Kochanieńka: 7 words (ruska, szkocka, hawajska, kochaniutka, kochanieńka, ciekawska).
    declension!("kochanieńka", 7, "~a", [gender: Feminine];
    nom: "~a", "~ie";
    gen_: "~iej", "~ich";
    dat: "~iej", "~im";
    acc: "~ą", _;
    ins: "~ą", "~imi";
    loc: "~iej", "~ich";
    voc: "~a", _;
    ),
    // Finanse: 7 words (dzieje, plewowce, finanse, ambaje, podwoje, manowce). Like Peryferie, except in 1 cell: gen pl.
    declension!("finanse", 7, "~e", [gender: MasculineInanimate], like Peryferie;
    gen_: _, "~ów";
    ),
    // Pożerca: 7 words (mięsożerca, roślinożerca, padlinożerca, liściożerca, trupożerca, mrówkożerca). Like Biorca, except in 1 cell: acc pl.
    declension!("pożerca", 7, "~a", like Biorca;
    acc: _, "~y";
    ),
    // Nomada: 7 words (monarcha, oligarcha, patriarcha, hierarcha, równiacha, autarcha). Like Niemowa, except in 2 cells: dat sg, loc sg.
    declension!("nomada", 7, "~a", [gender: MasculinePersonal], like Niemowa;
    dat: "~zie", _;
    loc: "~zie", _;
    ),
    // Modrzew: 7 words (modrzew, jedwab, korab, chlebuś, pikuś, źreb). Like Żółw, except in 1 cell: acc sg.
    declension!("modrzew", 7, "~", [gender: MasculineInanimate], like Żółw;
    acc: "~", _;
    ),
    // Perła: 6 words (jodła, miotła, perła, modła, wobła, kudła). Like Kiła, except in 1 cell: gen pl.
    declension!("perła", 6, "~ła", [gender: Feminine], like Kiła;
    gen_: _, "~eł";
    ),
    // Fax: 6 words (appendix, fax, boombox, telefax, duralex, januszex).
    declension!("fax", 6, "~x", [gender: MasculineInanimate];
    stem lemma: "~x- like obraz";
    stem gen_sg: "~ks- like obraz";
    voc: _, derived;
    ),
    // Kapo: 6 words (maestro, kapo, tato, romeo, bambo, wykidajło). Like Patron with `` after each pattern (`o` after ~), except in 1 cell: voc sg.
    declension!("kapo", 6, "~o", [gender: MasculinePersonal], like Patron with "", "o" after "~";
    voc: "~o", _;
    ),
    // Wzorzec: 6 words (marzec, dworzec, proporzec, kobierzec, wzorzec, korzec). Like Garniec.
    declension!("wzorzec", 6, "~ze~", [gender: MasculineInanimate], like Garniec;
    stem lemma: "~ze~- like obraz";
    ),
    // Lagier: 6 words (cukier, bunkier, łagier, ugier, lukier, lagier). Like Wicher.
    declension!("lagier", 6, "~ie~", [gender: MasculineInanimate], like Wicher;
    stem lemma: "~ie~- like obraz";
    ),
    // Piekło: 6 words (piekło, szkło, śmigło, sprzęgło, ponikło, cięgło). Like Gardło, except in 1 cell: gen pl.
    declension!("piekło", 6, "~ło", [gender: Neuter], like Gardło;
    gen_: _, "~ieł";
    ),
    // Cielec: 6 words (nosorożec, wyjec, krogulec, tęgoryjec, ryjec, cielec). Like Bykowiec, except in 1 cell: nom sg.
    declension!("cielec", 6, "~e~", like Bykowiec;
    nom: "~e~", _;
    ),
    // Bodziec: 6 words (bodziec, sadziec, udziec, antybodziec, chołodziec, grodziec). Like Łaziec, except in 1 cell: acc sg.
    declension!("bodziec", 6, "~zie~", [gender: MasculineInanimate], like Łaziec;
    acc: "~zie~", _;
    ),
    // Ankier: 6 words (wągier, lugier, jaskier, ablegier, bagier, ankier). Like Lagier, except in 1 cell: gen sg.
    declension!("ankier", 6, "~ie~", [gender: MasculineInanimate], like Lagier;
    gen_: "~~a", _;
    ),
    // Bruzda: 6 words (pizda, uzda, gwiazda, rozgwiazda, bruzda, brózda). Like Forma with `ˇ` after each pattern, except in 2 cells: dat sg, loc sg.
    declension!("bruzda", 6, "~aˇ", [gender: Feminine], like Forma with "ˇ";
    dat: "~zieˇ", _;
    loc: "~zieˇ", _;
    ),
    // Satelita: 6 words (satelita, niecnota, skarżypyta, skarżypięta, chwalipięta, wiercipięta). Like Forma with `ˇ` after each pattern (`ówˇ` after ~).
    declension!("satelita", 6, "~aˇ", [gender: MasculinePersonal], like Forma with "ˇ", "ówˇ" after "~";
    ),
    // Rożen: 6 words (lew, łeb, mrówkolew, bochen, rożen, świren). Like Szew, except in 1 cell: gen sg.
    declension!("rożen", 6, "~e~", like Szew;
    gen_: "~~a", _;
    ),
    // Trójliść: 6 words (liść, śmieć, nibyliść, staroć, trójliść, ciapeć). Like Kopeć.
    declension!("trójliść", 6, "~ć", [gender: MasculineInanimate], like Kopeć;
    stem lemma: "~ć- like obraz";
    ),
    // Kolega: 6 words (kolega, sługa, włóczęga, wardęga, wyga, mordęga). Like Łazęga, except in 1 cell: nom pl.
    declension!("kolega", 6, "~ga", like Łazęga;
    nom: _, "~dzy";
    ),
    // Ogar: 5 words (maluch, wałach, łakomczuch, flejtuch, kocmołuch). Like Pazur.
    declension!("ogar", 5, "~", [gender: MasculinePersonal], like Pazur;
    stem lemma: "~- like gospodarz";
    ),
    // Pole: 5 words (pole, morze, zboże, łoże, biopole). Like Bóbr, except in 5 cells: nom pl, gen pl, dat sg, loc sg, voc sg.
    declension!("pole", 5, "~o~e", [gender: Neuter], like Bóbr;
    stem lemma: "~o~e- like obraz";
    nom: _, "~o~a";
    gen_: _, "~ó~";
    dat: "~o~u", _;
    loc: "~o~u", _;
    voc: "~o~e", _;
    ),
    // Stary: 5 words (bury, stary, czarnoskóry, wikary, czerwonoskóry). Like Radny, except in 1 cell: nom pl.
    declension!("stary", 5, "~y", [gender: MasculinePersonal], like Radny;
    nom: _, "~zy";
    ),
    // Jaśniepani: 5 words (pani, jaśniepani, acani, acpani, asani). Like Ksieni, except in 2 cells: acc sg, voc sg.
    declension!("jaśniepani", 5, "~ni", [gender: Feminine], like Ksieni;
    acc: "~nią", _;
    voc: "~ni|~nie|~ń", _;
    ),
    // Cygan: 5 words (cygan, krajan, hiszpan, młodzian, zakrystian). Like Baran, except in 1 cell: nom pl.
    declension!("cygan", 5, "~", [gender: MasculinePersonal], like Baran;
    nom: _, "~ie";
    ),
    // Gródź: 5 words (powódź, łódź, gwóźdź, gródź, zaródź).
    declension!("gródź", 5, "~ó~ź";
    stem lemma: "~ó~ź- like obraz";
    stem gen_sg: "~o~zi- like przestrzeń";
    voc: _, derived;
    ),
    // Sędzia: 5 words (sędzia, hrabia, burgrabia, wicehrabia, margrabia). Like Niemowa, except in 4 cells: gen sg, dat sg, acc sg, loc sg.
    declension!("sędzia", 5, "~a", [gender: MasculinePersonal], like Niemowa;
    gen_: "~ego|~", _;
    dat: "~emu|~", _;
    acc: "~ego|~ę", _;
    loc: "~m|~", _;
    ),
    // Dziaduś: 5 words (tatuś, dziadziuś, wnuś, mężuś, dziaduś). Like Foryś, except in 1 cell: voc pl.
    declension!("dziaduś", 5, "~ś", [gender: MasculinePersonal], like Foryś;
    stem gen_sg: "~si- like król";
    voc: _, derived;
    ),
    // Handel: 5 words (handel, kaszel, bajzel, szabel, kużel). Like Pytel, except in 1 cell: gen sg.
    declension!("handel", 5, "~e~", [gender: MasculineInanimate], like Pytel;
    gen_: "~~u", _;
    ),
    // Chochoł: 5 words (migdał, chochoł, fioł, dziewięćsił, giczoł). Like Warchoł, except in 1 cell: acc sg.
    declension!("chochoł", 5, "~ł", [gender: MasculineInanimate], like Warchoł;
    acc: "~ł", _;
    ),
    // Boć: 5 words (gość, kmieć, boć, berbeć, komć). Like Trójliść, except in 1 cell: acc sg.
    declension!("boć", 5, "~ć", like Trójliść;
    acc: "~cia", _;
    ),
    // Topór: 5 words (topór, kościół, śpiwór, wór, ozór). Like Wybór, except in 1 cell: gen sg.
    declension!("topór", 5, "~ó~", [gender: MasculineInanimate], like Wybór;
    gen_: "~o~a", _;
    ),
    // Kozodój: 5 words (bóg, wróg, wódz, kozodój, półbóg). Like Bóbr, except in 1 cell: voc pl.
    declension!("kozodój", 5, "~ó~", [gender: MasculinePersonal], like Bóbr;
    stem gen_sg: "~o~- like król";
    voc: _, derived;
    ),
    // Peso: 5 words (peso, soul, quale, paparazzo, cannolo).
    declension!("peso", 5, "~";
    stem lemma: "~- like obraz";
    nom: _, "~s";
    gen_: "~", "~s";
    dat: "~", "~s";
    ins: "~", "~s";
    loc: "~", "~s";
    voc: "~", _;
    ),
    // Turkuć: 5 words (zięć, kić, cieć, przedwieć, turkuć). Like Boć, except in 1 cell: voc pl.
    declension!("turkuć", 5, "~ć", like Boć;
    stem gen_sg: "~ci- like garniec";
    voc: _, derived;
    ),
    // Igrzec: 5 words (mędrzec, starzec, igrzec, czarnogórzec, chytrzec). Like Mołojec, except in 1 cell: nom sg.
    declension!("igrzec", 5, "~ze~", [gender: MasculinePersonal], like Mołojec;
    nom: "~ze~", _;
    ),
    // Brzusiec: 5 words (krztusiec, półpasiec, osiec, piesiec, brzusiec).
    declension!("brzusiec", 5, "~sie~";
    stem lemma: "~sie~- like obraz";
    stem gen_sg: "~ś~- like garniec";
    voc: _, derived;
    ),
    // Suseł: 5 words (diabeł, suseł, wyżeł, paskosuseł, pięknosuseł). Like Czecheł with `ˇ` after each pattern, except in 1 cell: acc sg.
    declension!("suseł", 5, "~ełˇ", like Czecheł with "ˇ";
    acc: "~łaˇ", _;
    ),
    // Matrix: 4 words (matrix, pontifex, quincunx, xbox). Like Fax, except in 1 cell: gen sg.
    declension!("matrix", 4, "~x", like Fax;
    gen_: "~ksa", _;
    ),
    // Rup: 4 words (gap, rup, kurp, żąp). Like Żółw, except in 1 cell: voc pl.
    declension!("rup", 4, "~", like Żółw;
    stem gen_sg: "~i- like garniec";
    voc: _, derived;
    ),
    // Krzesany: 4 words (czerwony, spalony, leszy, krzesany). Like Radny, except in 1 cell: nom pl.
    declension!("krzesany", 4, "~y", like Radny;
    nom: _, "~e";
    ),
    // Tragi: 4 words (tragi, zwłoki, banialuki, szczypczyki). Like Stosunki, except in 1 cell: gen pl.
    declension!("tragi", 4, "~i", like Stosunki;
    gen_: _, "~";
    ),
    // Koło: 4 words (koło, czoło, zioło, sioło). Like Szkoła, except in 4 cells: nom pl, gen sg, dat sg, ins sg.
    declension!("koło", 4, "~oło", [gender: Neuter], like Szkoła;
    stem lemma: "~oło- like obraz";
    nom: _, "~oła";
    gen_: "~oła", _;
    dat: "~ołu", _;
    ins: "~ołem", _;
    ),
    // Babcia: 4 words (babcia, ciocia, żoncia, pańcia). Like Postać, except in 2 cells: gen pl, voc sg.
    declension!("babcia", 4, "~cia", [gender: Feminine], like Postać;
    stem lemma: "~ci- like babka";
    gen_: _, "~ć";
    voc: "~ciu", _;
    ),
    // Ołów: 4 words (ołów, nów, drób, tułów).
    declension!("ołów", 4, "~ó~", [gender: MasculineInanimate];
    stem lemma: "~ó~- like obraz";
    stem gen_sg: "~o~i- like ołów";
    voc: _, derived;
    ),
    // Amerykanin: 4 words (amerykanin, meksykanin, afroamerykanin, augustianin). Like Gorzowianin, except in 1 cell: gen pl.
    declension!("amerykanin", 4, "~in", [gender: MasculinePersonal], like Gorzowianin;
    gen_: _, "~ów";
    ),
    // Paznokieć: 4 words (paznokieć, kłykieć, dziegieć, knykieć).
    declension!("paznokieć", 4, "~~eć", [gender: MasculineInanimate];
    stem lemma: "~~eć- like obraz";
    stem gen_sg: "~c~- like grzebień";
    voc: _, derived;
    ),
    // Pieszy: 4 words (pieszy, starszy, tutejszy, podczaszy).
    declension!("pieszy", 4, "~zy", [gender: MasculinePersonal];
    stem lemma: "~z- like radny";
    nom: _, "~i";
    gen_: "~zego", "~zych";
    dat: "~zemu", "~zym";
    ins: "~zym", "~zymi";
    loc: "~zym", "~zych";
    voc: "~zy", _;
    ),
    // Córuś: 4 words (oś, matuś, córuś, przycieś). Like Mamusia, except in 1 cell: voc pl.
    declension!("córuś", 4, "~ś", [gender: Feminine], like Mamusia;
    stem lemma: "~ś- like obraz";
    stem gen_sg: "~si- like przestrzeń";
    voc: _, derived;
    ),
    // Krabołów: 4 words (dziób, wygwizdów, krabołów, wydmuchów). Like Obóz, except in 1 cell: gen sg.
    declension!("krabołów", 4, "~ó~", [gender: MasculineInanimate], like Obóz;
    gen_: "~o~a", _;
    ),
    // Węzeł: 4 words (węzeł, hydrowęzeł, guzeł, radiowęzeł).
    declension!("węzeł", 4, "~zeł", [gender: MasculineInanimate];
    stem lemma: "~zeł- like obraz";
    nom: _, "~zły";
    gen_: "~zła", "~złów";
    dat: "~złowi", "~złom";
    ins: "~złem", "~złami";
    loc: "~źle", "~złach";
    voc: "~źle", _;
    ),
    // Nadczłowiek: 4 words (nadczłowiek, podczłowiek, git-człowiek, praczłowiek).
    declension!("nadczłowiek", 4, "~człow~ek", [gender: MasculinePersonal];
    stem lemma: "~człow~ek- like gospodarz";
    nom: _, "~ludz~e";
    gen_: "~człow~eka", "~ludz~";
    dat: "~człow~ekowi", "~ludz~om";
    ins: "~człow~ekiem", "~ludźm~";
    loc: "~człow~eku", "~ludz~ach";
    voc: "~człow~eku", _;
    ),
    // Misiek: 4 words (łosiek, jasiek, misiek, mosiek). Like Brzusiec, except in 2 cells: acc sg, voc pl.
    declension!("misiek", 4, "~sie~", like Brzusiec;
    stem gen_sg: "~ś~- like język";
    acc: "~ś~a", _;
    voc: _, derived;
    ),
    // Szmaja: 4 words (kaznodzieja, szuja, fleja, szmaja). Like Nadzieja, except in 1 cell: gen pl.
    declension!("szmaja", 4, "~ja", [gender: MasculinePersonal], like Nadzieja;
    gen_: _, "~jów";
    ),
    // Kruszec: 4 words (smalec, kruszec, wądolec, modrzejec). Like Palec, except in 1 cell: gen sg.
    declension!("kruszec", 4, "~e~", [gender: MasculineInanimate], like Palec;
    gen_: "~~u", _;
    ),
    // Watażka: 4 words (watażka, rozrabiaka, zabijaka, wywłoka). Like Babka, except in 1 cell: gen pl.
    declension!("watażka", 4, "~ka", [gender: MasculinePersonal], like Babka;
    gen_: _, "~ków";
    ),
    // Kaszuba: 4 words (kaszuba, człeczyna, biedaczyna, urzędniczyna). Like Paliwoda, except in 1 cell: nom pl.
    declension!("kaszuba", 4, "~a", [gender: MasculinePersonal], like Paliwoda;
    nom: _, "~i";
    ),
    // Grzebuła: 4 words (obrzępała, grzebała, grzebuła, guzdrała). Like Kiła, except in 2 cells: gen pl, voc pl.
    declension!("grzebuła", 4, "~ła", [gender: MasculinePersonal], like Kiła;
    gen_: _, "~łów|~ł";
    voc: _, "~łowie|~ły";
    ),
    // Gamuła: 4 words (gęgała, gamuła, niezguła, rykała). Like Kiła, except in 1 cell: nom pl.
    declension!("gamuła", 4, "~ła", [gender: MasculinePersonal], like Kiła;
    nom: _, "~łowie|~ły";
    ),
    // Homarzec: 4 words (nurzec, dwuparzec, skorzec, homarzec). Like Hycel, except in 1 cell: nom sg.
    declension!("homarzec", 4, "~ze~", [gender: MasculineAnimate], like Hycel;
    nom: "~ze~", _;
    ),
    // Łupień: 4 words (ślepień, skupień, szkarłupień, łupień).
    declension!("łupień", 4, "~~eń";
    stem gen_sg: "~n~- like grzebień";
    nom: "~~eń", _;
    acc: "~n~a", _;
    voc: _, derived;
    ),
    // Kościec: 4 words (czyściec, kościec, gościec, króciec).
    declension!("kościec", 4, "~~iec", [gender: MasculineInanimate];
    stem lemma: "~~iec- like obraz";
    stem gen_sg: "~ć~- like garniec";
    voc: _, derived;
    ),
    // Toinowate: 4 words (wszystkie, toinowate, błonkoskrzydłe, niewymowne). Like Peryferie, except in 5 cells: gen pl, dat pl, acc pl, ins pl, loc pl.
    declension!("toinowate", 4, "~e", like Peryferie;
    gen_: _, "~ych";
    dat: _, "~ym";
    acc: _, "~e";
    ins: _, "~ymi";
    loc: _, "~ych";
    ),
    // Hasło: 4 words (masło, wiosło, hasło, koromysło). Like Gardło with `ˇ` after each pattern.
    declension!("hasło", 4, "~łoˇ", [gender: Neuter], like Gardło with "ˇ";
    ),
    // Sierpień: 4 words (sierpień, pień, stopień, ropień). Like Soczeń with `ˇ` after each pattern.
    declension!("sierpień", 4, "~eńˇ", [gender: MasculineInanimate], like Soczeń with "ˇ";
    ),
    // Mms: 4 words (sms, dj, vip, mms). Like Gps, except in 2 cells: gen sg, acc sg.
    declension!("mms", 4, "~", like Gps;
    gen_: "~-a|~-u", _;
    acc: "~-a|~", _;
    ),
    // Chłop: 4 words (kat, acan, chłop, acpan). Like Sas, except in 1 cell: dat sg.
    declension!("chłop", 4, "~", [gender: MasculinePersonal], like Sas;
    dat: "~u|~owi", _;
    ),
    // Miara: 4 words (wiara, jazda, ofiara, miara).
    declension!("miara", 4, "~a~a", [gender: Feminine];
    stem lemma: "~a~- like babka";
    nom: _, "~a~y";
    gen_: "~a~y", "~a~";
    dat: "~e~ze", "~a~om";
    ins: "~a~ą", "~a~ami";
    loc: "~e~ze", "~a~ach";
    voc: "~a~o", _;
    ),
    // Wsio: 4 words (sio, wsio, miodzio, brzusio). Like Piec with `` after each pattern (`o` after ~).
    declension!("wsio", 4, "~o", like Piec with "", "o" after "~";
    ),
    // Like: 4 words (remake, shake, like, duperele).
    declension!("like", 4, "~e";
    stem lemma: "~e- like obraz";
    nom: _, "~i";
    gen_: "~om", "~e";
    dat: "~ami", "~ach";
    ins: "~iem", _;
    ),
    // Kuchnia: 3 words (pusia, buzia, trusia). Like Kicia, except in 1 cell: voc sg.
    declension!("kuchnia", 3, "~a", like Kicia;
    voc: "~o", _;
    ),
    // Ogień: 3 words (ogień, baniopień, rówień). Like Łupień, except in 1 cell: acc sg.
    declension!("ogień", 3, "~~eń", like Łupień;
    acc: "~~eń", _;
    ),
    // Ubikwist: 3 words (oszust, przychlast, ubikwist). Like Kolorysta, except in 5 cells: nom pl, gen sg, dat sg, ins sg, voc sg.
    declension!("ubikwist", 3, "~st", like Kolorysta;
    stem lemma: "~st- like gospodarz";
    nom: _, "~sty";
    gen_: "~sta", _;
    dat: "~stowi", _;
    ins: "~stem", _;
    voc: "~ście", _;
    ),
    // Akonto: 3 words (divertimento, akonto, dyskonto). Like Agent, except in 4 cells: nom pl, gen pl, dat sg, voc sg.
    declension!("akonto", 3, "~to", [gender: Neuter], like Agent;
    stem lemma: "~to- like obraz";
    nom: _, "~ta";
    gen_: _, "~et";
    dat: "~tu", _;
    voc: "~to", _;
    ),
    // Brzdąc: 3 words (truposz, brzdąc, raciądz). Like Dobrodziej, except in 1 cell: voc pl.
    declension!("brzdąc", 3, "~", [gender: MasculinePersonal], like Dobrodziej;
    stem gen_sg: "~- like bykowiec";
    voc: _, derived;
    ),
    // Sosna: 3 words (wiosna, brosma, sosna).
    declension!("sosna", 3, "~s~a", [gender: Feminine];
    stem lemma: "~s~- like babka";
    nom: _, "~s~y";
    gen_: "~s~y", "~se~";
    dat: "~ś~ie", "~s~om";
    ins: "~s~ą", "~s~ami";
    loc: "~ś~ie", "~s~ach";
    voc: "~s~o", _;
    ),
    // Kwiat: 3 words (kwiat, świat, powiat).
    declension!("kwiat", 3, "~at", [gender: MasculineInanimate];
    stem lemma: "~at- like obraz";
    nom: _, "~aty";
    gen_: "~atu", "~atów";
    dat: "~atowi", "~atom";
    ins: "~atem", "~atami";
    loc: "~ecie", "~atach";
    voc: "~ecie", _;
    ),
    // Brat: 3 words (brat, psubrat, półbrat). Like Agent, except in 6 cells: nom pl, gen pl, dat sg, dat pl, ins pl, loc pl.
    declension!("brat", 3, "~t", [gender: MasculinePersonal], like Agent;
    nom: _, "~cia";
    gen_: _, "~ci";
    dat: "~tu", "~ciom";
    ins: _, "~ćmi";
    loc: _, "~ciach";
    ),
    // Robota: 3 words (sobota, robota, cnota). Like Obrót, except in 5 cells: gen sg, gen pl, dat sg, ins sg, voc sg.
    declension!("robota", 3, "~ota", [gender: Feminine], like Obrót;
    stem lemma: "~ot- like babka";
    gen_: "~oty", "~ót";
    dat: "~ocie", _;
    ins: "~otą", _;
    voc: "~oto", _;
    ),
    // Cudo: 3 words (dildo, cudo, kupido). Like Studio, except in 1 cell: loc sg.
    declension!("cudo", 3, "~o", like Studio;
    loc: "~zie", _;
    ),
    // Pismo: 3 words (pismo, dziejopismo, rękopismo). Like Sosna, except in 5 cells: nom pl, gen sg, gen pl, dat sg, ins sg.
    declension!("pismo", 3, "~s~o", [gender: Neuter], like Sosna;
    stem lemma: "~s~o- like obraz";
    nom: _, "~s~a";
    gen_: "~s~a", "~s~";
    dat: "~s~u", _;
    ins: "~s~em", _;
    ),
    // Słoń: 3 words (słoń, szerszeń, nicień). Like Jeleń, except in 1 cell: acc pl.
    declension!("słoń", 3, "~ń", like Jeleń;
    acc: _, "~nie";
    ),
    // Ciało: 3 words (ciało, przeciwciało, antyciało).
    declension!("ciało", 3, "~ało", [gender: Neuter];
    stem lemma: "~ało- like obraz";
    nom: _, "~ała";
    gen_: "~ała", "~ał";
    dat: "~ału", "~ałom";
    ins: "~ałem", "~ałami";
    loc: "~ele", "~ałach";
    voc: "~ało", _;
    ),
    // Wrzesień: 3 words (mięsień, wrzesień, włosień).
    declension!("wrzesień", 3, "~s~eń";
    stem lemma: "~s~eń- like obraz";
    stem gen_sg: "~śn~- like grzebień";
    voc: _, derived;
    ),
    // Dzień: 3 words (grudzień, dzień, przechodzień). Like Łupień, except in 1 cell: nom pl.
    declension!("dzień", 3, "~z~eń", like Łupień;
    stem lemma: "~z~eń- like obraz";
    nom: _, "~n~";
    ),
    // Mnich: 3 words (włoch, mnich, wołoch).
    declension!("mnich", 3, "~ch", [gender: MasculinePersonal];
    stem lemma: "~ch- like gospodarz";
    nom: _, "~si";
    gen_: "~cha", "~chów";
    dat: "~chowi", "~chom";
    ins: "~chem", "~chami";
    loc: "~chu", "~chach";
    voc: "~chu", _;
    ),
    // Pierś: 3 words (pierś, gęś, nurogęś). Like Córuś, except in 1 cell: nom pl.
    declension!("pierś", 3, "~ś", [gender: Feminine], like Córuś;
    nom: _, "~si";
    ),
    // Dłoń: 3 words (dłoń, skroń, toń). Like Przestrzeń, except in 1 cell: ins pl.
    declension!("dłoń", 3, "~ń", [gender: Feminine], like Przestrzeń;
    ins: _, "~ńmi|~niami";
    ),
    // Sylwester: 3 words (laufer, koliber, sylwester). Like Kufer, except in 1 cell: acc sg.
    declension!("sylwester", 3, "~e~", like Kufer;
    acc: "~~a", _;
    ),
    // Kudły: 3 words (widły, kurwy, kudły). Like Sanki, except in 2 cells: nom sg, nom pl.
    declension!("kudły", 3, "~~y", [gender: Feminine], like Sanki;
    nom: "~~y", "~~y";
    ),
    // Dziecko: 3 words (dziecko, błocko, psiecko).
    declension!("dziecko", 3, "~cko", [gender: Neuter];
    stem lemma: "~cko- like obraz";
    nom: _, "~ci";
    gen_: "~cka", "~ci";
    dat: "~cku", "~ciom";
    ins: "~ckiem", "~ćmi";
    loc: "~cku", "~ciach";
    voc: "~cko", _;
    ),
    // Woźnica: 3 words (pijanica, woźnica, hulajdusza). Like Moc with `` after each pattern (`a` after ~), except in 3 cells: gen pl, acc sg, voc sg.
    declension!("woźnica", 3, "~a", [gender: MasculinePersonal], like Moc with "", "a" after "~";
    gen_: _, "~ów";
    acc: "~ę", _;
    voc: "~o", _;
    ),
    // Dola: 3 words (topola, dola, rola). Like Głowa, except in 4 cells: nom pl, gen sg, dat sg, loc sg.
    declension!("dola", 3, "~o~a", [gender: Feminine], like Głowa;
    nom: _, "~o~e";
    gen_: "~o~i", _;
    dat: "~o~i", _;
    loc: "~o~i", _;
    ),
    // Książę: 3 words (książę, arcyksiążę, xiążę).
    declension!("książę", 3, "~ążę", [gender: MasculinePersonal];
    nom: "~ążę", "~ążęta";
    gen_: "~ęcia|~ążęcia", "~ążąt";
    dat: "~ęciu|~ążęciu", "~ążętom";
    acc: "~ęcia|~ążęcia", _;
    ins: "~ęciem|~ążęciem", "~ążętami";
    loc: "~ęciu|~ążęciu", "~ążętach";
    voc: "~ążę", _;
    ),
    // Mamcia: 3 words (prababcia, łapcia, mamcia). Like Babcia, except in 2 cells: gen pl, voc sg.
    declension!("mamcia", 3, "~cia", [gender: Feminine], like Babcia;
    gen_: _, "~ć|~ci";
    voc: "~cio", _;
    ),
    // Szczygieł: 3 words (szczygieł, bargieł, szkieł). Like Warchoł, except in 1 cell: nom sg.
    declension!("szczygieł", 3, "~ieł", like Warchoł;
    nom: "~ieł", _;
    ),
    // Księga: 3 words (przysięga, księga, xięga).
    declension!("księga", 3, "~ęga", [gender: Feminine];
    stem lemma: "~ęg- like babka";
    nom: _, "~ęgi";
    gen_: "~ęgi", "~ąg";
    dat: "~ędze", "~ęgom";
    ins: "~ęgą", "~ęgami";
    loc: "~ędze", "~ęgach";
    voc: "~ęgo", _;
    ),
    // Oryl: 3 words (pedryl, acefal, oryl). Like Król, except in 1 cell: gen pl.
    declension!("oryl", 3, "~", [gender: MasculinePersonal], like Król;
    gen_: _, "~i|~ów";
    ),
    // Ociec: 3 words (kosaciec, ociec, kiściec). Like Kościec, except in 1 cell: acc sg.
    declension!("ociec", 3, "~~iec", like Kościec;
    acc: "~ć~a", _;
    ),
    // Roczeń: 3 words (uczeń, truteń, roczeń). Like Jeleń.
    declension!("roczeń", 3, "~eń", like Jeleń;
    stem lemma: "~- like uczeń";
    ),
    // Karzeł: 3 words (orzeł, karzeł, toporzeł). Like Warchoł, except in 1 cell: nom sg.
    declension!("karzeł", 3, "~zeł", [gender: MasculineAnimate], like Warchoł;
    nom: "~zeł", _;
    ),
    // Kwadrans: 3 words (pasjans, kwadrans, kontredans). Like Nos, except in 1 cell: nom pl.
    declension!("kwadrans", 3, "~", like Nos;
    nom: _, "~e|~y";
    ),
    // Święta: 3 words (oczęta, święta, karcięta). Like Sanki, except in 6 cells: nom sg, nom pl, gen pl, dat pl, ins pl, loc pl.
    declension!("święta", 3, "~ę~a", [gender: Neuter], like Sanki;
    nom: "~ę~a", "~ę~a";
    gen_: _, "~ą~";
    dat: _, "~ę~om";
    ins: _, "~ę~ami";
    loc: _, "~ę~ach";
    ),
    // Czecheł: 3 words (supeł, kubeł, czecheł). Like Warchoł.
    declension!("czecheł", 3, "~eł", [gender: MasculineInanimate], like Warchoł;
    stem lemma: "~eł- like obraz";
    ),
    // Cakiel: 3 words (bargiel, kukiel, cakiel). Like Figiel, except in 1 cell: acc sg.
    declension!("cakiel", 3, "~ie~", [gender: MasculineAnimate], like Figiel;
    acc: "~~a", _;
    ),
    // Opój: 3 words (podwój, opój, darmostój). Like Pokój, except in 2 cells: gen sg, acc sg.
    declension!("opój", 3, "~ój", like Pokój;
    gen_: "~oja", _;
    acc: "~oja", _;
    ),
    // Koleżka: 3 words (koleżka, batiuszka, wędzikiszka). Like Władyka, except in 1 cell: nom pl.
    declension!("koleżka", 3, "~ka", [gender: MasculinePersonal], like Władyka;
    nom: _, "~kowie";
    ),
    // Atmosferyki: 1 word (atmosferyki). Like Sanki, except in 5 cells: nom pl, gen pl, dat pl, ins pl, loc pl.
    declension!("atmosferyki", 1, "~~i", like Sanki;
    nom: _, "~m~i";
    gen_: _, "~m~ów";
    dat: _, "~m~om";
    ins: _, "~m~ami";
    loc: _, "~m~ach";
    ),
    // Bodziszkowate: 1 word (bodziszkowate). Like Sanki, except in 6 cells: nom sg, nom pl, gen pl, dat pl, ins pl, loc pl.
    declension!("bodziszkowate", 1, "~z~e", like Sanki;
    nom: "~z~e", "~~e";
    gen_: _, "~~ych";
    dat: _, "~~ym";
    ins: _, "~~ymi";
    loc: _, "~~ych";
    ),
    // Bakembardy: 1 word (bakembardy). Like Sanki, except in 6 cells: nom sg, nom pl, gen pl, dat pl, ins pl, loc pl.
    declension!("bakembardy", 1, "~m~y", like Sanki;
    nom: "~m~y", "~n~y";
    gen_: _, "~n~ów";
    dat: _, "~n~om";
    ins: _, "~n~ami";
    loc: _, "~n~ach";
    ),
];
