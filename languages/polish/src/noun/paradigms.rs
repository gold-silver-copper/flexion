//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~nie`, `założenie`: the stem and `nie`). A stem in two pieces (`~e~`, `bębenek`) has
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
    /// Like `obraz`: 4,538 words.
    Obraz,
    /// Like `założenie`: 4,177 words.
    Założenie,
    /// Like `babka`: 4,173 words.
    Babka,
    /// Like `forma`: 2,777 words.
    Forma,
    /// Like `linia`: 2,410 words.
    Linia,
    /// Like `sieć`: 1,504 words.
    Sieć,
    /// Like `różnica`: 1,125 words.
    Różnica,
    /// Like `język`: 849 words.
    Język,
    /// Like `ciąg`: 816 words.
    Ciąg,
    /// Like `gospodarz`: 796 words.
    Gospodarz,
    /// Like `drzewo`: 757 words.
    Drzewo,
    /// Like `chłopak`: 747 words.
    Chłopak,
    /// Like `bębenek`: 677 words.
    Bębenek,
    /// Like `baran`: 613 words.
    Baran,
    /// Like `życie`: 583 words.
    Życie,
    /// Like `wilk`: 447 words.
    Wilk,
    /// Like `dyrektor`: 393 words.
    Dyrektor,
    /// Like `klucz`: 305 words.
    Klucz,
    /// Like `baranek`: 304 words.
    Baranek,
    /// Like `ekonom`: 278 words.
    Ekonom,
    /// Like `sztuka`: 271 words.
    Sztuka,
    /// Like `poeta`: 267 words.
    Poeta,
    /// Like `nos`: 261 words.
    Nos,
    /// Like `panel`: 261 words.
    Panel,
    /// Like `kolorysta`: 241 words.
    Kolorysta,
    /// Like `jabłko`: 241 words.
    Jabłko,
    /// Like `pazur`: 239 words.
    Pazur,
    /// Like `powietrze`: 229 words.
    Powietrze,
    /// Like `przypadek`: 213 words.
    Przypadek,
    /// Like `stanowisko`: 209 words.
    Stanowisko,
    /// Like `przymówca`: 197 words.
    Przymówca,
    /// Like `studium`: 183 words.
    Studium,
    /// Like `patron`: 173 words.
    Patron,
    /// Like `garniec`: 166 words.
    Garniec,
    /// Like `papież`: 163 words.
    Papież,
    /// Like `woźny`: 158 words.
    Woźny,
    /// Like `pedant`: 147 words.
    Pedant,
    /// Like `stara`: 147 words.
    Stara,
    /// Like `rodzaj`: 146 words.
    Rodzaj,
    /// Like `figura`: 143 words.
    Figura,
    /// Like `chrystusowiec`: 143 words.
    Chrystusowiec,
    /// Like `braha`: 129 words.
    Braha,
    /// Like `gorzowianin`: 126 words.
    Gorzowianin,
    /// Like `agent`: 116 words.
    Agent,
    /// Like `gardło`: 113 words.
    Gardło,
    /// Like `świadek`: 109 words.
    Świadek,
    /// Like `wybór`: 106 words.
    Wybór,
    /// Like `ksieni`: 100 words.
    Ksieni,
    /// Like `moc`: 97 words.
    Moc,
    /// Like `jaźwiec`: 95 words.
    Jaźwiec,
    /// Like `gody`: 93 words.
    Gody,
    /// Like `głowa`: 93 words.
    Głowa,
    /// Like `blizna`: 89 words.
    Blizna,
    /// Like `animusz`: 88 words.
    Animusz,
    /// Like `strateg`: 83 words.
    Strateg,
    /// Like `pytel`: 79 words.
    Pytel,
    /// Like `bożę`: 71 words.
    Bożę,
    /// Like `live`: 70 words.
    Live,
    /// Like `posłaniec`: 66 words.
    Posłaniec,
    /// Like `porękawiczne`: 66 words.
    Porękawiczne,
    /// Like `robot`: 64 words.
    Robot,
    /// Like `aerya`: 64 words.
    Aerya,
    /// Like `bot`: 64 words.
    Bot,
    /// Like `koniec`: 57 words.
    Koniec,
    /// Like `dudy`: 57 words.
    Dudy,
    /// Like `piec`: 56 words.
    Piec,
    /// Like `sanki`: 51 words.
    Sanki,
    /// Like `przestrzeń`: 50 words.
    Przestrzeń,
    /// Like `obóz`: 49 words.
    Obóz,
    /// Like `grzebień`: 49 words.
    Grzebień,
    /// Like `neofita`: 49 words.
    Neofita,
    /// Like `stosunki`: 44 words.
    Stosunki,
    /// Like `preliminaria`: 44 words.
    Preliminaria,
    /// Like `powód`: 42 words.
    Powód,
    /// Like `tępogłów`: 41 words.
    Tępogłów,
    /// Like `postać`: 39 words.
    Postać,
    /// Like `wojna`: 38 words.
    Wojna,
    /// Like `pokój`: 38 words.
    Pokój,
    /// Like `lis`: 38 words.
    Lis,
    /// Like `jeleń`: 37 words.
    Jeleń,
    /// Like `funt`: 36 words.
    Funt,
    /// Like `konik`: 36 words.
    Konik,
    /// Like `peryferie`: 35 words.
    Peryferie,
    /// Like `kufer`: 33 words.
    Kufer,
    /// Like `nadzieja`: 32 words.
    Nadzieja,
    /// Like `paliwoda`: 30 words.
    Paliwoda,
    /// Like `figiel`: 29 words.
    Figiel,
    /// Like `palec`: 29 words.
    Palec,
    /// Like `szyja`: 28 words.
    Szyja,
    /// Like `przechera`: 28 words.
    Przechera,
    /// Like `swak`: 27 words.
    Swak,
    /// Like `raróg`: 26 words.
    Raróg,
    /// Like `panna`: 26 words.
    Panna,
    /// Like `dół`: 24 words.
    Dół,
    /// Like `foryś`: 24 words.
    Foryś,
    /// Like `czerwoniec`: 24 words.
    Czerwoniec,
    /// Like `krosta`: 23 words.
    Krosta,
    /// Like `kąt`: 23 words.
    Kąt,
    /// Like `serce`: 22 words.
    Serce,
    /// Like `mołojec`: 22 words.
    Mołojec,
    /// Like `zrąb`: 22 words.
    Zrąb,
    /// Like `generał`: 21 words.
    Generał,
    /// Like `wróbel`: 21 words.
    Wróbel,
    /// Like `szaber`: 20 words.
    Szaber,
    /// Like `próg`: 20 words.
    Próg,
    /// Like `niemowa`: 20 words.
    Niemowa,
    /// Like `rzeź`: 19 words.
    Rzeź,
    /// Like `ziarno`: 19 words.
    Ziarno,
    /// Like `rezonans`: 18 words.
    Rezonans,
    /// Like `złe`: 18 words.
    Złe,
    /// Like `rozgrywający`: 18 words.
    Rozgrywający,
    /// Like `piętro`: 18 words.
    Piętro,
    /// Like `warchoł`: 18 words.
    Warchoł,
    /// Like `hycel`: 18 words.
    Hycel,
    /// Like `luty`: 17 words.
    Luty,
    /// Like `król`: 15 words.
    Król,
    /// Like `grodza`: 15 words.
    Grodza,
    /// Like `rajca`: 15 words.
    Rajca,
    /// Like `okno`: 15 words.
    Okno,
    /// Like `szefowa`: 15 words.
    Szefowa,
    /// Like `oskarżony`: 15 words.
    Oskarżony,
    /// Like `krew`: 15 words.
    Krew,
    /// Like `noga`: 15 words.
    Noga,
    /// Like `kochanieńki`: 14 words.
    Kochanieńki,
    /// Like `kupiec`: 14 words.
    Kupiec,
    /// Like `żagiew`: 14 words.
    Żagiew,
    /// Like `nożyce`: 14 words.
    Nożyce,
    /// Like `żigolo`: 14 words.
    Żigolo,
    /// Like `gps`: 14 words.
    Gps,
    /// Like `łoś`: 13 words.
    Łoś,
    /// Like `mały`: 13 words.
    Mały,
    /// Like `ramię`: 13 words.
    Ramię,
    /// Like `dynia`: 13 words.
    Dynia,
    /// Like `zjazd`: 13 words.
    Zjazd,
    /// Like `mamusia`: 13 words.
    Mamusia,
    /// Like `pauper`: 13 words.
    Pauper,
    /// Like `bliźni`: 13 words.
    Bliźni,
    /// Like `odpowiedź`: 12 words.
    Odpowiedź,
    /// Like `studio`: 12 words.
    Studio,
    /// Like `chorąży`: 12 words.
    Chorąży,
    /// Like `łosoś`: 12 words.
    Łosoś,
    /// Like `usta`: 12 words.
    Usta,
    /// Like `kiła`: 11 words.
    Kiła,
    /// Like `nieumarły`: 11 words.
    Nieumarły,
    /// Like `bańka`: 11 words.
    Bańka,
    /// Like `krąg`: 11 words.
    Krąg,
    /// Like `żółw`: 10 words.
    Żółw,
    /// Like `władyka`: 10 words.
    Władyka,
    /// Like `łazęga`: 10 words.
    Łazęga,
    /// Like `kicia`: 10 words.
    Kicia,
    /// Like `kopeć`: 10 words.
    Kopeć,
    /// Like `giez`: 10 words.
    Giez,
    /// Like `wiciądz`: 10 words.
    Wiciądz,
    /// Like `chudzina`: 10 words.
    Chudzina,
    /// Like `hardcore`: 9 words.
    Hardcore,
    /// Like `arbiter`: 9 words.
    Arbiter,
    /// Like `kuluary`: 9 words.
    Kuluary,
    /// Like `sunia`: 9 words.
    Sunia,
    /// Like `sypialny`: 9 words.
    Sypialny,
    /// Like `obrót`: 9 words.
    Obrót,
    /// Like `soczeń`: 9 words.
    Soczeń,
    /// Like `celt`: 9 words.
    Celt,
    /// Like `ukrainiec`: 9 words.
    Ukrainiec,
    /// Like `trójliść`: 9 words.
    Trójliść,
    /// Like `szkoła`: 9 words.
    Szkoła,
    /// Like `kolugo`: 9 words.
    Kolugo,
    /// Like `ucho`: 8 words.
    Ucho,
    /// Like `bóbr`: 8 words.
    Bóbr,
    /// Like `igła`: 8 words.
    Igła,
    /// Like `druga`: 8 words.
    Druga,
    /// Like `lelek`: 8 words.
    Lelek,
    /// Like `łaziec`: 8 words.
    Łaziec,
    /// Like `gusła`: 8 words.
    Gusła,
    /// Like `andrzejki`: 8 words.
    Andrzejki,
    /// Like `finanse`: 8 words.
    Finanse,
    /// Like `kleszcz`: 8 words.
    Kleszcz,
    /// Like `ożóg`: 8 words.
    Ożóg,
    /// Like `szew`: 8 words.
    Szew,
    /// Like `drożdże`: 7 words.
    Drożdże,
    /// Like `łabędź`: 7 words.
    Łabędź,
    /// Like `perła`: 7 words.
    Perła,
    /// Like `pożerca`: 7 words.
    Pożerca,
    /// Like `nomada`: 7 words.
    Nomada,
    /// Like `modrzew`: 7 words.
    Modrzew,
    /// Like `boć`: 7 words.
    Boć,
    /// Like `pole`: 6 words.
    Pole,
    /// Like `fax`: 6 words.
    Fax,
    /// Like `szpenio`: 6 words.
    Szpenio,
    /// Like `kapo`: 6 words.
    Kapo,
    /// Like `wzorzec`: 6 words.
    Wzorzec,
    /// Like `lagier`: 6 words.
    Lagier,
    /// Like `piekło`: 6 words.
    Piekło,
    /// Like `cygan`: 6 words.
    Cygan,
    /// Like `cielec`: 6 words.
    Cielec,
    /// Like `gródź`: 6 words.
    Gródź,
    /// Like `bodziec`: 6 words.
    Bodziec,
    /// Like `ankier`: 6 words.
    Ankier,
    /// Like `bruzda`: 6 words.
    Bruzda,
    /// Like `rożen`: 6 words.
    Rożen,
    /// Like `kolega`: 6 words.
    Kolega,
    /// Like `stary`: 5 words.
    Stary,
    /// Like `jaśniepani`: 5 words.
    Jaśniepani,
    /// Like `paznokieć`: 5 words.
    Paznokieć,
    /// Like `sędzia`: 5 words.
    Sędzia,
    /// Like `dziaduś`: 5 words.
    Dziaduś,
    /// Like `handel`: 5 words.
    Handel,
    /// Like `węzeł`: 5 words.
    Węzeł,
    /// Like `chochoł`: 5 words.
    Chochoł,
    /// Like `męczybuła`: 5 words.
    Męczybuła,
    /// Like `sztuciec`: 5 words.
    Sztuciec,
    /// Like `hasło`: 5 words.
    Hasło,
    /// Like `topór`: 5 words.
    Topór,
    /// Like `roczeń`: 5 words.
    Roczeń,
    /// Like `kozodój`: 5 words.
    Kozodój,
    /// Like `peso`: 5 words.
    Peso,
    /// Like `igrzec`: 5 words.
    Igrzec,
    /// Like `brzusiec`: 5 words.
    Brzusiec,
    /// Like `suseł`: 5 words.
    Suseł,
    /// Like `czech`: 4 words.
    Czech,
    /// Like `matrix`: 4 words.
    Matrix,
    /// Like `pismo`: 4 words.
    Pismo,
    /// Like `krzesany`: 4 words.
    Krzesany,
    /// Like `tragi`: 4 words.
    Tragi,
    /// Like `pierś`: 4 words.
    Pierś,
    /// Like `koło`: 4 words.
    Koło,
    /// Like `babcia`: 4 words.
    Babcia,
    /// Like `ołów`: 4 words.
    Ołów,
    /// Like `kejter`: 4 words.
    Kejter,
    /// Like `amerykanin`: 4 words.
    Amerykanin,
    /// Like `pieszy`: 4 words.
    Pieszy,
    /// Like `córuś`: 4 words.
    Córuś,
    /// Like `księga`: 4 words.
    Księga,
    /// Like `krabołów`: 4 words.
    Krabołów,
    /// Like `przychodzień`: 4 words.
    Przychodzień,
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
    /// Like `cakiel`: 4 words.
    Cakiel,
    /// Like `grzebuła`: 4 words.
    Grzebuła,
    /// Like `homarzec`: 4 words.
    Homarzec,
    /// Like `koleżka`: 4 words.
    Koleżka,
    /// Like `toinowate`: 4 words.
    Toinowate,
    /// Like `niecnota`: 4 words.
    Niecnota,
    /// Like `sierpień`: 4 words.
    Sierpień,
    /// Like `bryś`: 4 words.
    Bryś,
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
    /// Like `trance`: 4 words.
    Trance,
    /// Like `kuchnia`: 3 words.
    Kuchnia,
    /// Like `ogień`: 3 words.
    Ogień,
    /// Like `ubikwist`: 3 words.
    Ubikwist,
    /// Like `media`: 3 words.
    Media,
    /// Like `akonto`: 3 words.
    Akonto,
    /// Like `brzdąc`: 3 words.
    Brzdąc,
    /// Like `łupień`: 3 words.
    Łupień,
    /// Like `sosna`: 3 words.
    Sosna,
    /// Like `kwiat`: 3 words.
    Kwiat,
    /// Like `miesiąc`: 3 words.
    Miesiąc,
    /// Like `brat`: 3 words.
    Brat,
    /// Like `robota`: 3 words.
    Robota,
    /// Like `rup`: 3 words.
    Rup,
    /// Like `cudo`: 3 words.
    Cudo,
    /// Like `słoń`: 3 words.
    Słoń,
    /// Like `coś`: 3 words.
    Coś,
    /// Like `ciało`: 3 words.
    Ciało,
    /// Like `wrzesień`: 3 words.
    Wrzesień,
    /// Like `dłoń`: 3 words.
    Dłoń,
    /// Like `przedwieć`: 3 words.
    Przedwieć,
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
    /// Like `oryl`: 3 words.
    Oryl,
    /// Like `ociec`: 3 words.
    Ociec,
    /// Like `jegier`: 3 words.
    Jegier,
    /// Like `karzeł`: 3 words.
    Karzeł,
    /// Like `jedwab`: 3 words.
    Jedwab,
    /// Like `kwadrans`: 3 words.
    Kwadrans,
    /// Like `dziewosłąb`: 3 words.
    Dziewosłąb,
    /// Like `święta`: 3 words.
    Święta,
    /// Like `czecheł`: 3 words.
    Czecheł,
    /// Like `ludź`: 3 words.
    Ludź,
    /// Like `misio`: 3 words.
    Misio,
    /// Like `opój`: 3 words.
    Opój,
    /// Like `atmosferyki`: 1 word.
    Atmosferyki,
    /// Like `bodziszkowate`: 1 word.
    Bodziszkowate,
    /// Like `bakembardy`: 1 word.
    Bakembardy,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 296] = [
        Declension::Obraz,
        Declension::Założenie,
        Declension::Babka,
        Declension::Forma,
        Declension::Linia,
        Declension::Sieć,
        Declension::Różnica,
        Declension::Język,
        Declension::Ciąg,
        Declension::Gospodarz,
        Declension::Drzewo,
        Declension::Chłopak,
        Declension::Bębenek,
        Declension::Baran,
        Declension::Życie,
        Declension::Wilk,
        Declension::Dyrektor,
        Declension::Klucz,
        Declension::Baranek,
        Declension::Ekonom,
        Declension::Sztuka,
        Declension::Poeta,
        Declension::Nos,
        Declension::Panel,
        Declension::Kolorysta,
        Declension::Jabłko,
        Declension::Pazur,
        Declension::Powietrze,
        Declension::Przypadek,
        Declension::Stanowisko,
        Declension::Przymówca,
        Declension::Studium,
        Declension::Patron,
        Declension::Garniec,
        Declension::Papież,
        Declension::Woźny,
        Declension::Pedant,
        Declension::Stara,
        Declension::Rodzaj,
        Declension::Figura,
        Declension::Chrystusowiec,
        Declension::Braha,
        Declension::Gorzowianin,
        Declension::Agent,
        Declension::Gardło,
        Declension::Świadek,
        Declension::Wybór,
        Declension::Ksieni,
        Declension::Moc,
        Declension::Jaźwiec,
        Declension::Gody,
        Declension::Głowa,
        Declension::Blizna,
        Declension::Animusz,
        Declension::Strateg,
        Declension::Pytel,
        Declension::Bożę,
        Declension::Live,
        Declension::Posłaniec,
        Declension::Porękawiczne,
        Declension::Robot,
        Declension::Aerya,
        Declension::Bot,
        Declension::Koniec,
        Declension::Dudy,
        Declension::Piec,
        Declension::Sanki,
        Declension::Przestrzeń,
        Declension::Obóz,
        Declension::Grzebień,
        Declension::Neofita,
        Declension::Stosunki,
        Declension::Preliminaria,
        Declension::Powód,
        Declension::Tępogłów,
        Declension::Postać,
        Declension::Wojna,
        Declension::Pokój,
        Declension::Lis,
        Declension::Jeleń,
        Declension::Funt,
        Declension::Konik,
        Declension::Peryferie,
        Declension::Kufer,
        Declension::Nadzieja,
        Declension::Paliwoda,
        Declension::Figiel,
        Declension::Palec,
        Declension::Szyja,
        Declension::Przechera,
        Declension::Swak,
        Declension::Raróg,
        Declension::Panna,
        Declension::Dół,
        Declension::Foryś,
        Declension::Czerwoniec,
        Declension::Krosta,
        Declension::Kąt,
        Declension::Serce,
        Declension::Mołojec,
        Declension::Zrąb,
        Declension::Generał,
        Declension::Wróbel,
        Declension::Szaber,
        Declension::Próg,
        Declension::Niemowa,
        Declension::Rzeź,
        Declension::Ziarno,
        Declension::Rezonans,
        Declension::Złe,
        Declension::Rozgrywający,
        Declension::Piętro,
        Declension::Warchoł,
        Declension::Hycel,
        Declension::Luty,
        Declension::Król,
        Declension::Grodza,
        Declension::Rajca,
        Declension::Okno,
        Declension::Szefowa,
        Declension::Oskarżony,
        Declension::Krew,
        Declension::Noga,
        Declension::Kochanieńki,
        Declension::Kupiec,
        Declension::Żagiew,
        Declension::Nożyce,
        Declension::Żigolo,
        Declension::Gps,
        Declension::Łoś,
        Declension::Mały,
        Declension::Ramię,
        Declension::Dynia,
        Declension::Zjazd,
        Declension::Mamusia,
        Declension::Pauper,
        Declension::Bliźni,
        Declension::Odpowiedź,
        Declension::Studio,
        Declension::Chorąży,
        Declension::Łosoś,
        Declension::Usta,
        Declension::Kiła,
        Declension::Nieumarły,
        Declension::Bańka,
        Declension::Krąg,
        Declension::Żółw,
        Declension::Władyka,
        Declension::Łazęga,
        Declension::Kicia,
        Declension::Kopeć,
        Declension::Giez,
        Declension::Wiciądz,
        Declension::Chudzina,
        Declension::Hardcore,
        Declension::Arbiter,
        Declension::Kuluary,
        Declension::Sunia,
        Declension::Sypialny,
        Declension::Obrót,
        Declension::Soczeń,
        Declension::Celt,
        Declension::Ukrainiec,
        Declension::Trójliść,
        Declension::Szkoła,
        Declension::Kolugo,
        Declension::Ucho,
        Declension::Bóbr,
        Declension::Igła,
        Declension::Druga,
        Declension::Lelek,
        Declension::Łaziec,
        Declension::Gusła,
        Declension::Andrzejki,
        Declension::Finanse,
        Declension::Kleszcz,
        Declension::Ożóg,
        Declension::Szew,
        Declension::Drożdże,
        Declension::Łabędź,
        Declension::Perła,
        Declension::Pożerca,
        Declension::Nomada,
        Declension::Modrzew,
        Declension::Boć,
        Declension::Pole,
        Declension::Fax,
        Declension::Szpenio,
        Declension::Kapo,
        Declension::Wzorzec,
        Declension::Lagier,
        Declension::Piekło,
        Declension::Cygan,
        Declension::Cielec,
        Declension::Gródź,
        Declension::Bodziec,
        Declension::Ankier,
        Declension::Bruzda,
        Declension::Rożen,
        Declension::Kolega,
        Declension::Stary,
        Declension::Jaśniepani,
        Declension::Paznokieć,
        Declension::Sędzia,
        Declension::Dziaduś,
        Declension::Handel,
        Declension::Węzeł,
        Declension::Chochoł,
        Declension::Męczybuła,
        Declension::Sztuciec,
        Declension::Hasło,
        Declension::Topór,
        Declension::Roczeń,
        Declension::Kozodój,
        Declension::Peso,
        Declension::Igrzec,
        Declension::Brzusiec,
        Declension::Suseł,
        Declension::Czech,
        Declension::Matrix,
        Declension::Pismo,
        Declension::Krzesany,
        Declension::Tragi,
        Declension::Pierś,
        Declension::Koło,
        Declension::Babcia,
        Declension::Ołów,
        Declension::Kejter,
        Declension::Amerykanin,
        Declension::Pieszy,
        Declension::Córuś,
        Declension::Księga,
        Declension::Krabołów,
        Declension::Przychodzień,
        Declension::Nadczłowiek,
        Declension::Misiek,
        Declension::Szmaja,
        Declension::Kruszec,
        Declension::Watażka,
        Declension::Kaszuba,
        Declension::Cakiel,
        Declension::Grzebuła,
        Declension::Homarzec,
        Declension::Koleżka,
        Declension::Toinowate,
        Declension::Niecnota,
        Declension::Sierpień,
        Declension::Bryś,
        Declension::Mms,
        Declension::Chłop,
        Declension::Miara,
        Declension::Wsio,
        Declension::Like,
        Declension::Trance,
        Declension::Kuchnia,
        Declension::Ogień,
        Declension::Ubikwist,
        Declension::Media,
        Declension::Akonto,
        Declension::Brzdąc,
        Declension::Łupień,
        Declension::Sosna,
        Declension::Kwiat,
        Declension::Miesiąc,
        Declension::Brat,
        Declension::Robota,
        Declension::Rup,
        Declension::Cudo,
        Declension::Słoń,
        Declension::Coś,
        Declension::Ciało,
        Declension::Wrzesień,
        Declension::Dłoń,
        Declension::Przedwieć,
        Declension::Kudły,
        Declension::Dziecko,
        Declension::Woźnica,
        Declension::Dola,
        Declension::Książę,
        Declension::Mamcia,
        Declension::Szczygieł,
        Declension::Oryl,
        Declension::Ociec,
        Declension::Jegier,
        Declension::Karzeł,
        Declension::Jedwab,
        Declension::Kwadrans,
        Declension::Dziewosłąb,
        Declension::Święta,
        Declension::Czecheł,
        Declension::Ludź,
        Declension::Misio,
        Declension::Opój,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 296] = [
    // Obraz: 4,538 words (gratis, barter, swap, abandon, abdomen, abort).
    declension!("obraz", 4538, "~", [gender: MasculineInanimate];
    stem lemma: "~- like obraz";
    stem gen_sg: "~- like obraz";
    voc: _, derived;
    ),
    // Założenie: 4,177 words (mulczowanie, wykształcenie, śniadanie, widzenie, życzenie, skrzyżowanie).
    declension!("założenie", 4177, "~nie", [gender: Neuter];
    stem lemma: "~nie- like obraz";
    nom: _, "~nia";
    gen_: "~nia", "~ń";
    dat: "~niu", "~niom";
    ins: "~niem", "~niami";
    loc: "~niu", "~niach";
    voc: "~nie", _;
    ),
    // Babka: 4,173 words (matka, dziewczynka, mrówka, kaczka, matematyka, dziwka).
    declension!("babka", 4173, "~ka", [gender: Feminine];
    stem lemma: "~k- like babka";
    nom: _, "~ki";
    gen_: "~ki", "~ek";
    dat: "~ce", "~kom";
    ins: "~ką", "~kami";
    loc: "~ce", "~kach";
    voc: "~ko", _;
    ),
    // Forma: 2,777 words (arietta, henna, magenta, tuba, zebra, lama). Like Obraz, except in 5 cells: gen sg, gen pl, dat sg, ins sg, voc sg.
    declension!("forma", 2777, "~a", [gender: Feminine], like Obraz;
    stem lemma: "~- like babka";
    gen_: "~y", "~";
    dat: "~ie", _;
    ins: "~ą", _;
    voc: "~o", _;
    ),
    // Linia: 2,410 words (aria, koala, impala, sepia, tortilla, familia). Like Forma, except in 5 cells: nom pl, gen sg, gen pl, dat sg, loc sg.
    declension!("linia", 2410, "~a", [gender: Feminine], like Forma;
    nom: _, "~e";
    gen_: "~i", "~i";
    dat: "~i", _;
    loc: "~i", _;
    ),
    // Sieć: 1,504 words (długość, miłość, wysokość, kość, przyjemność, żółć).
    declension!("sieć", 1504, "~ć", [gender: Feminine];
    stem lemma: "~ć- like obraz";
    stem gen_sg: "~ci- like sieć";
    voc: _, derived;
    ),
    // Różnica: 1,125 words (pizza, cebula, wieża, pula, cola, tarantula). Like Forma, except in 3 cells: nom pl, dat sg, loc sg.
    declension!("różnica", 1125, "~a", [gender: Feminine], like Forma;
    nom: _, "~e";
    dat: "~y", _;
    loc: "~y", _;
    ),
    // Język: 849 words (słownik, musik, bug, nick, wok, pik). Like Obraz, except in 1 cell: voc pl.
    declension!("język", 849, "~", [gender: MasculineInanimate], like Obraz;
    stem gen_sg: "~- like język";
    voc: _, derived;
    ),
    // Ciąg: 816 words (bank, meeting, gag, balik, barak, talk). Like Język, except in 1 cell: gen sg.
    declension!("ciąg", 816, "~", [gender: MasculineInanimate], like Język;
    gen_: "~u", _;
    ),
    // Gospodarz: 796 words (nauczyciel, baseball, softball, idol, troll, quetzal). Like Język, except in 1 cell: voc pl.
    declension!("gospodarz", 796, "~", like Język;
    stem lemma: "~- like gospodarz";
    stem gen_sg: "~- like gospodarz";
    voc: _, derived;
    ),
    // Drzewo: 757 words (zero, pseudo, tempo, sombrero, limo, kimono). Like Forma, except in 4 cells: nom pl, gen sg, dat sg, ins sg.
    declension!("drzewo", 757, "~o", [gender: Neuter], like Forma;
    stem lemma: "~o- like obraz";
    nom: _, "~a";
    gen_: "~a", _;
    dat: "~u", _;
    ins: "~em", _;
    ),
    // Chłopak: 747 words (chłopak, rock, uzbek, stoik, alkoholik, beatnik).
    declension!("chłopak", 747, "~k", [gender: MasculinePersonal];
    stem lemma: "~k- like gospodarz";
    nom: _, "~cy";
    gen_: "~ka", "~ków";
    dat: "~kowi", "~kom";
    ins: "~kiem", "~kami";
    loc: "~ku", "~kach";
    voc: "~ku", _;
    ),
    // Bębenek: 677 words (kwiatek, jeden, podwieczorek, zaimek, ogórek, ogonek).
    declension!("bębenek", 677, "~e~", [gender: MasculineInanimate];
    stem lemma: "~e~- like obraz";
    stem gen_sg: "~~- like język";
    voc: _, derived;
    ),
    // Baran: 613 words (as, ban, won, humanoid, jaguar, elf). Like Obraz, except in 1 cell: gen sg.
    declension!("baran", 613, "~", like Obraz;
    stem lemma: "~- like gospodarz";
    gen_: "~a", _;
    ),
    // Życie: 583 words (zdjęcie, nadużycie, wyjście, życie, picie, kopnięcie).
    declension!("życie", 583, "~cie", [gender: Neuter];
    stem lemma: "~cie- like obraz";
    nom: _, "~cia";
    gen_: "~cia", "~ć";
    dat: "~ciu", "~ciom";
    ins: "~ciem", "~ciami";
    loc: "~ciu", "~ciach";
    voc: "~cie", _;
    ),
    // Wilk: 447 words (drink, fag, york, wack, blog, frank). Like Język.
    declension!("wilk", 447, "~", like Język;
    stem lemma: "~- like gospodarz";
    ),
    // Dyrektor: 393 words (writer, matador, premier, operator, translator, puer). Like Baran, except in 3 cells: nom pl, loc sg, voc sg.
    declension!("dyrektor", 393, "~", [gender: MasculinePersonal], like Baran;
    nom: _, "~zy";
    loc: "~ze", _;
    voc: "~ze", _;
    ),
    // Klucz: 305 words (bel, oral, real, mail, label, anal). Like Gospodarz, except in 1 cell: acc sg.
    declension!("klucz", 305, "~", [gender: MasculineInanimate], like Gospodarz;
    acc: "~", _;
    ),
    // Baranek: 304 words (berek, turek, fenek, kotek, głupek, kanarek). Like Bębenek, except in 1 cell: acc sg.
    declension!("baranek", 304, "~e~", like Bębenek;
    acc: "~~a", _;
    ),
    // Ekonom: 278 words (businessman, down, shogun, mason, cherub, fan). Like Baran, except in 1 cell: nom pl.
    declension!("ekonom", 278, "~", [gender: MasculinePersonal], like Baran;
    nom: _, "~i";
    ),
    // Sztuka: 271 words (galaktyka, fizyka, suka, deka, luka, logika). Like Babka, except in 1 cell: gen pl.
    declension!("sztuka", 271, "~ka", [gender: Feminine], like Babka;
    gen_: _, "~k";
    ),
    // Poeta: 267 words (poeta, idiota, andabata, telefonista, barista, homoseksualista). Like Kaszuba with `ˇ` after each pattern.
    declension!("poeta", 267, "~aˇ", [gender: MasculinePersonal], like Kaszuba with "ˇ";
    ),
    // Nos: 261 words (van, om, penis, klin, gram, gem). Like Obraz, except in 1 cell: gen sg.
    declension!("nos", 261, "~", [gender: MasculineInanimate], like Obraz;
    gen_: "~a", _;
    ),
    // Panel: 261 words (deal, mundial, industrial, musical, symbol, bal). Like Klucz, except in 2 cells: gen sg, gen pl.
    declension!("panel", 261, "~", [gender: MasculineInanimate], like Klucz;
    gen_: "~u", "~i";
    ),
    // Kolorysta: 241 words (starosta, akwarelista, pejzażysta, nacjonalista, pacyfista, marksista).
    declension!("kolorysta", 241, "~sta", [gender: MasculinePersonal];
    stem lemma: "~st- like babka";
    nom: _, "~ści";
    gen_: "~sty", "~stów";
    dat: "~ście", "~stom";
    ins: "~stą", "~stami";
    loc: "~ście", "~stach";
    voc: "~sto", _;
    ),
    // Jabłko: 241 words (oko, jabłko, ciastko, jajko, łóżko, zło). Like Bębenek, except in 4 cells: nom pl, gen pl, dat sg, voc sg.
    declension!("jabłko", 241, "~~o", [gender: Neuter], like Bębenek;
    stem lemma: "~~o- like obraz";
    nom: _, "~~a";
    gen_: _, "~e~";
    dat: "~~u", _;
    voc: "~~o", _;
    ),
    // Pazur: 239 words (absorber, router, laser, gender, ar, generator). Like Dyrektor, except in 3 cells: nom pl, acc sg, acc pl.
    declension!("pazur", 239, "~", [gender: MasculineInanimate], like Dyrektor;
    nom: _, "~y";
    acc: "~", "~y";
    ),
    // Powietrze: 229 words (image, college, cache, quiche, upgrade, freestyle). Like Klucz with `` after each pattern (`e` after ~), except in 3 cells: nom pl, dat sg, voc sg.
    declension!("powietrze", 229, "~e", like Klucz with "", "e" after "~";
    nom: _, "~a";
    dat: "~u", _;
    voc: "~e", _;
    ),
    // Przypadek: 213 words (budynek, poniedziałek, wtorek, czwartek, piątek, porządek). Like Bębenek, except in 1 cell: gen sg.
    declension!("przypadek", 213, "~e~", [gender: MasculineInanimate], like Bębenek;
    gen_: "~~u", _;
    ),
    // Stanowisko: 209 words (embargo, bingo, logo, tango, imago, mleko). Like Drzewo, except in 2 cells: ins sg, loc sg.
    declension!("stanowisko", 209, "~o", [gender: Neuter], like Drzewo;
    ins: "~iem", _;
    loc: "~u", _;
    ),
    // Przymówca: 197 words (samobójca, kierowca, przestępca, kłamca, morderca, zwycięzca). Like Różnica, except in 2 cells: nom pl, gen pl.
    declension!("przymówca", 197, "~a", [gender: MasculinePersonal], like Różnica;
    nom: _, "~y";
    gen_: _, "~ów";
    ),
    // Studium: 183 words (plenum, petroleum, tellurium, minimum, medium, interregnum).
    declension!("studium", 183, "~um", [gender: Neuter];
    stem lemma: "~um- like obraz";
    nom: _, "~a";
    gen_: "~um", "~ów";
    dat: "~um", "~om";
    ins: "~um", "~ami";
    loc: "~um", "~ach";
    voc: "~um", _;
    ),
    // Patron: 173 words (car, boss, crush, rom, baron, earl). Like Baran, except in 1 cell: voc pl.
    declension!("patron", 173, "~", [gender: MasculinePersonal], like Baran;
    stem gen_sg: "~- like patron";
    voc: _, derived;
    ),
    // Garniec: 166 words (czerwiec, lipiec, lotniskowiec, nikiel, kasztanowiec, lodowiec). Like Bębenek, except in 1 cell: voc pl.
    declension!("garniec", 166, "~ie~", [gender: MasculineInanimate], like Bębenek;
    stem lemma: "~ie~- like obraz";
    stem gen_sg: "~~- like garniec";
    voc: _, derived;
    ),
    // Papież: 163 words (boy, wij, wal, macintosh, gul, buc). Like Gospodarz, except in 1 cell: voc pl.
    declension!("papież", 163, "~", like Gospodarz;
    stem gen_sg: "~- like garniec";
    voc: _, derived;
    ),
    // Woźny: 158 words (ty, czarny, srebrny, szczepowy, młody, zły).
    declension!("woźny", 158, "~y", [gender: MasculinePersonal];
    stem lemma: "~- like woźny";
    stem gen_sg: "~- like woźny";
    voc: _, derived;
    ),
    // Pedant: 147 words (pedant, adherent, facet, got, pilot, protestant). Like Ekonom with `ˇ` after each pattern.
    declension!("pedant", 147, "~ˇ", [gender: MasculinePersonal], like Ekonom with "ˇ";
    ),
    // Stara: 147 words (rzeczpospolita, stara, narzeczona, stała, badana, pochodna).
    declension!("stara", 147, "~a", [gender: Feminine];
    stem gen_sg: "~- like stara";
    nom: "~a", _;
    acc: "~ą", _;
    voc: _, derived;
    ),
    // Rodzaj: 146 words (haj, lunch, weltschmerz, stretch, pic, raj). Like Panel, except in 1 cell: gen pl.
    declension!("rodzaj", 146, "~", [gender: MasculineInanimate], like Panel;
    gen_: _, "~ów";
    ),
    // Figura: 143 words (podłoga, manga, omega, fuga, toga, saga). Like Forma, except in 2 cells: dat sg, loc sg.
    declension!("figura", 143, "~a", [gender: Feminine], like Forma;
    dat: "~ze", _;
    loc: "~ze", _;
    ),
    // Chrystusowiec: 143 words (chłopiec, niemiec, sportowiec, kieszonkowiec, naukowiec, głupiec). Like Garniec, except in 2 cells: acc sg, voc pl.
    declension!("chrystusowiec", 143, "~ie~", [gender: MasculinePersonal], like Garniec;
    stem gen_sg: "~~- like chłopiec";
    acc: "~~a", _;
    voc: _, derived;
    ),
    // Braha: 129 words (mucha, marcha, pacha, locha, synekdocha, ropucha).
    declension!("braha", 129, "~ha", [gender: Feminine];
    stem lemma: "~h- like babka";
    stem gen_sg: "~- like braha";
    voc: _, derived;
    ),
    // Gorzowianin: 126 words (rosjanin, kosowianin, germanin, muzułmanin, rzymianin, wegetarianin).
    declension!("gorzowianin", 126, "~in", [gender: MasculinePersonal];
    stem lemma: "~in- like gospodarz";
    nom: _, "~ie";
    gen_: "~ina", "~";
    dat: "~inowi", "~om";
    ins: "~inem", "~ami";
    loc: "~inie", "~ach";
    voc: "~inie", _;
    ),
    // Agent: 116 words (bękart, kmiot, archont, dewiant, koalicjant, familiant).
    declension!("agent", 116, "~t", [gender: MasculinePersonal];
    stem lemma: "~t- like gospodarz";
    nom: _, "~ci";
    gen_: "~ta", "~tów";
    dat: "~towi", "~tom";
    ins: "~tem", "~tami";
    loc: "~cie", "~tach";
    voc: "~cie", _;
    ),
    // Gardło: 113 words (liczydło, źródło, mydło, skrzydło, światło, abecadło).
    declension!("gardło", 113, "~ło", [gender: Neuter];
    stem lemma: "~ło- like obraz";
    nom: _, "~ła";
    gen_: "~ła", "~eł";
    dat: "~łu", "~łom";
    ins: "~łem", "~łami";
    loc: "~le", "~łach";
    voc: "~ło", _;
    ),
    // Świadek: 109 words (bratanek, dziadek, stryjek, wujek, skrzypek, potomek). Like Baranek, except in 1 cell: nom pl.
    declension!("świadek", 109, "~e~", [gender: MasculinePersonal], like Baranek;
    nom: _, "~~owie";
    ),
    // Wybór: 106 words (mór, sól, wieczór, bór, lód, roztwór).
    declension!("wybór", 106, "~ó~", [gender: MasculineInanimate];
    stem lemma: "~ó~- like obraz";
    stem gen_sg: "~o~- like wybór";
    voc: _, derived;
    ),
    // Ksieni: 100 words (sprzedawczyni, dawczyni, bogini, dozorczyni, morderczyni, zdrajczyni).
    declension!("ksieni", 100, "~ni", [gender: Feminine];
    nom: "~ni", "~nie";
    gen_: "~ni", "~ń";
    dat: "~ni", "~niom";
    acc: "~nię", _;
    ins: "~nią", "~niami";
    loc: "~ni", "~niach";
    voc: "~ni", _;
    ),
    // Moc: 97 words (dal, noc, pomoc, moc, stal, rzecz). Like Różnica, except in 1 cell: voc pl.
    declension!("moc", 97, "~", [gender: Feminine], like Różnica;
    stem lemma: "~- like obraz";
    stem gen_sg: "~- like moc";
    voc: _, derived;
    ),
    // Jaźwiec: 95 words (kręgowiec, leniwiec, samiec, jaźwiec, jeżowiec, browiec). Like Garniec, except in 2 cells: acc sg, voc pl.
    declension!("jaźwiec", 95, "~ie~", [gender: MasculineAnimate], like Garniec;
    stem gen_sg: "~~- like jaźwiec";
    acc: "~~a", _;
    voc: _, derived;
    ),
    // Gody: 93 words (my, ony, derby, wy, alimenty, szachy). Like Obraz, except in 7 cells: nom sg, gen sg, dat sg, acc sg, ins sg, loc sg, ….
    declension!("gody", 93, "~y", like Obraz;
    nom: "~y", _;
    gen_: derived, _;
    dat: derived, _;
    acc: derived, _;
    ins: derived, _;
    loc: derived, _;
    voc: derived, _;
    ),
    // Głowa: 93 words (krowa, siostra, woda, koza, brzoza, środa).
    declension!("głowa", 93, "~o~a", [gender: Feminine];
    stem lemma: "~o~- like babka";
    nom: _, "~o~y";
    gen_: "~o~y", "~ó~";
    dat: "~o~ie", "~o~om";
    ins: "~o~ą", "~o~ami";
    loc: "~o~ie", "~o~ach";
    voc: "~o~o", _;
    ),
    // Blizna: 89 words (mężczyzna, trucizna, polszczyzna, płaszczyzna, staropolszczyzna, babizna).
    declension!("blizna", 89, "~z~a", [gender: Feminine];
    stem lemma: "~z~- like babka";
    nom: _, "~z~y";
    gen_: "~z~y", "~z~";
    dat: "~ź~ie", "~z~om";
    ins: "~z~ą", "~z~ami";
    loc: "~ź~ie", "~z~ach";
    voc: "~z~o", _;
    ),
    // Animusz: 88 words (jidysz, lesz, mulcz, deszcz, busz, sojusz). Like Klucz, except in 1 cell: gen sg.
    declension!("animusz", 88, "~", [gender: MasculineInanimate], like Klucz;
    gen_: "~u", _;
    ),
    // Strateg: 83 words (paleontolog, geolog, zoolog, biolog, chirurg, archeolog).
    declension!("strateg", 83, "~g", [gender: MasculinePersonal];
    stem lemma: "~g- like gospodarz";
    nom: _, "~dzy|~gowie";
    gen_: "~ga", "~gów";
    dat: "~gowi", "~gom";
    ins: "~giem", "~gami";
    loc: "~gu", "~gach";
    voc: "~gu", _;
    ),
    // Pytel: 79 words (diesel, prequel, sequel, mendel, axel, nobel). Like Bębenek, except in 3 cells: nom pl, gen pl, ins sg.
    declension!("pytel", 79, "~e~", [gender: MasculineInanimate], like Bębenek;
    nom: _, "~~e";
    gen_: _, "~~i";
    ins: "~~em", _;
    ),
    // Bożę: 71 words (cielę, zwierzę, jagnię, niemowlę, szczenię, pisklę).
    declension!("bożę", 71, "~ę", [gender: Neuter];
    stem lemma: "~ę- like obraz";
    nom: _, "~ęta";
    gen_: "~ęcia", "~ąt";
    dat: "~ęciu", "~ętom";
    ins: "~ęciem", "~ętami";
    loc: "~ęciu", "~ętach";
    voc: "~ę", _;
    ),
    // Live: 70 words (abdest, most, list, house, live, test). Like Obraz with `ˇ` after each pattern.
    declension!("live", 70, "~ˇ", [gender: MasculineInanimate], like Obraz with "ˇ";
    ),
    // Posłaniec: 66 words (goniec, mieszkaniec, posłaniec, wybraniec, japoniec, skazaniec).
    declension!("posłaniec", 66, "~nie~", [gender: MasculinePersonal];
    stem gen_sg: "~ń~- like chłopiec";
    nom: "~nie~", _;
    acc: "~ń~a", _;
    voc: _, derived;
    ),
    // Porękawiczne: 66 words (polski, ruski, dane, nic, ktoś, drugi).
    declension!("porękawiczne", 66, "~";
    stem lemma: "~- like obraz";
    nom: _, "~e";
    gen_: "~ego", "~ch";
    dat: "~emu", "~m";
    ins: "~m", "~mi";
    loc: "~m", "~ch";
    voc: "~", _;
    ),
    // Robot: 64 words (robot, fart, but, grapefruit, bat, bet). Like Nos with `ˇ` after each pattern.
    declension!("robot", 64, "~ˇ", like Nos with "ˇ";
    ),
    // Aerya: 64 words (quenya, partya, historya, abjuracya, abdykacya, ablucya). Like Linia, except in 1 cell: gen pl.
    declension!("aerya", 64, "~a", [gender: Feminine], like Linia;
    gen_: _, "~j";
    ),
    // Bot: 64 words (bot, wombat, fit, set, shot, croissant). Like Baran with `ˇ` after each pattern.
    declension!("bot", 64, "~ˇ", like Baran with "ˇ";
    ),
    // Koniec: 57 words (koniec, taniec, kaganiec, trawieniec, karbieniec, pszeniec). Like Posłaniec, except in 2 cells: acc sg, voc pl.
    declension!("koniec", 57, "~nie~", [gender: MasculineInanimate], like Posłaniec;
    stem gen_sg: "~ń~- like garniec";
    acc: "~nie~", _;
    voc: _, derived;
    ),
    // Dudy: 57 words (nary, mary, imieniny, urodziny, rajstopy, dudy). Like Gody, except in 1 cell: voc pl.
    declension!("dudy", 57, "~y", [gender: Feminine], like Gody;
    stem gen_sg: "~- like dudy";
    voc: _, derived;
    ),
    // Piec: 56 words (maj, falafel, grill, lej, wic, koc). Like Klucz, except in 1 cell: voc pl.
    declension!("piec", 56, "~", [gender: MasculineInanimate], like Klucz;
    stem gen_sg: "~- like garniec";
    voc: _, derived;
    ),
    // Sanki: 51 words (oni, nożyczki, sanki, spodenki, rzutki, kąpielówki).
    declension!("sanki", 51, "~~i", [gender: Feminine];
    nom: "~~i", "~~i";
    gen_: _, "~e~";
    dat: _, "~~om";
    ins: _, "~~ami";
    loc: _, "~~ach";
    ),
    // Przestrzeń: 50 words (broń, jesień, zieleń, otchłań, czerń, czerwień). Like Ksieni, except in 1 cell: gen pl.
    declension!("przestrzeń", 50, "~ń", [gender: Feminine], like Ksieni;
    stem lemma: "~ń- like obraz";
    gen_: _, "~ni";
    ),
    // Obóz: 49 words (obóz, cudzysłów, sposób, źródłosłów, wąwóz, bób). Like Wybór, except in 1 cell: voc pl.
    declension!("obóz", 49, "~ó~", [gender: MasculineInanimate], like Wybór;
    stem gen_sg: "~o~- like obraz";
    voc: _, derived;
    ),
    // Grzebień: 49 words (jęczmień, grzebień, korzeń, kamień, promień, wapń). Like Przestrzeń, except in 1 cell: voc pl.
    declension!("grzebień", 49, "~ń", [gender: MasculineInanimate], like Przestrzeń;
    stem gen_sg: "~ni- like grzebień";
    voc: _, derived;
    ),
    // Neofita: 49 words (tata, hipokryta, sumita, kosmita, nekromanta, katecheta). Like Agent, except in 4 cells: gen sg, dat sg, ins sg, voc sg.
    declension!("neofita", 49, "~ta", like Agent;
    stem lemma: "~t- like babka";
    gen_: "~ty", _;
    dat: "~cie", _;
    ins: "~tą", _;
    voc: "~to", _;
    ),
    // Stosunki: 44 words (souvlaki, tzatziki, korki, stringi, dzięki, siki). Like Gody, except in 2 cells: nom sg, nom pl.
    declension!("stosunki", 44, "~i", like Gody;
    nom: "~i", "~i";
    ),
    // Preliminaria: 44 words (regalia, militaria, studia, realia, scholia, miscellanea). Like Gody, except in 2 cells: nom sg, nom pl.
    declension!("preliminaria", 44, "~a", [gender: Neuter], like Gody;
    nom: "~a", "~a";
    ),
    // Powód: 42 words (przychód, dochód, bród, samochód, miód, zawód). Like Wybór, except in 2 cells: loc sg, voc sg.
    declension!("powód", 42, "~ó~", [gender: MasculineInanimate], like Wybór;
    loc: "~o~zie", _;
    voc: "~o~zie", _;
    ),
    // Tępogłów: 41 words (bóbr, sokół, myszołów, rybołów, szablodziób, mól). Like Obóz, except in 2 cells: gen sg, acc sg.
    declension!("tępogłów", 41, "~ó~", like Obóz;
    gen_: "~o~a", _;
    acc: "~o~a", _;
    ),
    // Postać: 39 words (garść, postać, brać, paproć, przepaść, płoć). Like Sieć, except in 1 cell: voc pl.
    declension!("postać", 39, "~ć", [gender: Feminine], like Sieć;
    stem gen_sg: "~ci- like przestrzeń";
    voc: _, derived;
    ),
    // Wojna: 38 words (kurwa, sarna, pochwa, bitwa, podeszwa, wojna). Like Jabłko, except in 5 cells: nom pl, gen sg, dat sg, ins sg, loc sg.
    declension!("wojna", 38, "~~a", [gender: Feminine], like Jabłko;
    stem lemma: "~~- like babka";
    nom: _, "~~y";
    gen_: "~~y", _;
    dat: "~~ie", _;
    ins: "~~ą", _;
    loc: "~~ie", _;
    ),
    // Pokój: 38 words (napój, pokój, obój, spokój, kolcowój, przekrój).
    declension!("pokój", 38, "~ój", [gender: MasculineInanimate];
    stem lemma: "~ój- like obraz";
    stem gen_sg: "~o- like pokój";
    voc: _, derived;
    ),
    // Lis: 38 words (hobbit, gnat, golem, lis, ocelot, mutant). Like Baran, except in 1 cell: voc pl.
    declension!("lis", 38, "~", [gender: MasculinePersonal], like Baran;
    stem gen_sg: "~- like lis";
    voc: _, derived;
    ),
    // Jeleń: 37 words (koń, jeleń, leń, okoń, gryzoń, drań). Like Grzebień, except in 1 cell: acc sg.
    declension!("jeleń", 37, "~ń", like Grzebień;
    acc: "~nia", _;
    ),
    // Funt: 36 words (saprofit, szablogrzbiet, wełnolot, łat, liściolot, szarpidrut). Like Agent, except in 1 cell: nom pl.
    declension!("funt", 36, "~t", like Agent;
    nom: _, "~ty";
    ),
    // Konik: 36 words (kruk, byk, pstrąg, tuńczyk, kurczak, konik). Like Wilk, except in 1 cell: voc pl.
    declension!("konik", 36, "~", like Wilk;
    stem gen_sg: "~- like konik";
    voc: _, derived;
    ),
    // Peryferie: 35 words (puzzle, beagle, wakacje, ferie, skrzypce, manele). Like Gody, except in 3 cells: nom sg, nom pl, gen pl.
    declension!("peryferie", 35, "~e", like Gody;
    nom: "~e", "~e";
    gen_: _, "~i";
    ),
    // Kufer: 33 words (cylinder, tender, aster, meander, plaster, blister). Like Chrystusowiec, except in 1 cell: loc sg.
    declension!("kufer", 33, "~e~", like Chrystusowiec;
    stem lemma: "~e~- like obraz";
    loc: "~~ze", _;
    ),
    // Nadzieja: 32 words (rakija, onomatopeja, boja, almeja, nadzieja, leja).
    declension!("nadzieja", 32, "~ja", [gender: Feminine];
    stem lemma: "~j- like babka";
    nom: _, "~je";
    gen_: "~i", "~i";
    dat: "~i", "~jom";
    ins: "~ją", "~jami";
    loc: "~i", "~jach";
    voc: "~jo", _;
    ),
    // Paliwoda: 30 words (casanova, nuda, fujara, frajda, gamajda, kutwa). Like Forma, except in 1 cell: gen pl.
    declension!("paliwoda", 30, "~a", like Forma;
    gen_: _, "~ów";
    ),
    // Figiel: 29 words (cyngiel, żagiel, węgiel, cyrkiel, bajgiel, cugiel). Like Garniec, except in 1 cell: gen pl.
    declension!("figiel", 29, "~ie~", [gender: MasculineInanimate], like Garniec;
    gen_: _, "~~i";
    ),
    // Palec: 29 words (widelec, palec, zawilec, hamulec, gargulec, walec). Like Pytel, except in 1 cell: voc pl.
    declension!("palec", 29, "~e~", [gender: MasculineInanimate], like Pytel;
    stem gen_sg: "~~- like garniec";
    voc: _, derived;
    ),
    // Szyja: 28 words (aleja, baja, faja, szyja, żmija, leluja). Like Nadzieja, except in 1 cell: gen pl.
    declension!("szyja", 28, "~ja", [gender: Feminine], like Nadzieja;
    gen_: _, "~j";
    ),
    // Przechera: 28 words (hera, pediatra, geriatra, geometra, foniatra, psychiatra). Like Figura, except in 2 cells: nom pl, gen pl.
    declension!("przechera", 28, "~a", like Figura;
    nom: _, "~zy";
    gen_: _, "~ów";
    ),
    // Swak: 27 words (bask, geek, mag, berserk, belg, demagog). Like Wilk, except in 1 cell: nom pl.
    declension!("swak", 27, "~", [gender: MasculinePersonal], like Wilk;
    nom: _, "~owie";
    ),
    // Raróg: 26 words (stawonóg, minóg, czworonóg, widłoróg, raróg, jednoróg). Like Tępogłów, except in 1 cell: voc pl.
    declension!("raróg", 26, "~ó~", [gender: MasculineAnimate], like Tępogłów;
    stem gen_sg: "~o~- like konik";
    voc: _, derived;
    ),
    // Panna: 26 words (panna, wanna, iskra, gra, kra, trumna). Like Wojna, except in 1 cell: gen pl.
    declension!("panna", 26, "~~a", [gender: Feminine], like Wojna;
    gen_: _, "~ie~";
    ),
    // Dół: 24 words (stół, wół, protokół, dół, bawół, szczwół).
    declension!("dół", 24, "~ół";
    stem lemma: "~ół- like obraz";
    stem gen_sg: "~o- like dół";
    voc: _, derived;
    ),
    // Foryś: 24 words (miś, foryś, kiciuś, pracuś, rabuś, głuptaś).
    declension!("foryś", 24, "~ś";
    stem gen_sg: "~si- like garniec";
    nom: "~ś", _;
    acc: "~sia", _;
    voc: _, derived;
    ),
    // Czerwoniec: 24 words (rożeniec, zaskroniec, dzwoniec, płaziniec, żeniec, chowaniec). Like Koniec, except in 2 cells: acc sg, voc pl.
    declension!("czerwoniec", 24, "~nie~", like Koniec;
    stem gen_sg: "~ń~- like jaźwiec";
    acc: "~ń~a", _;
    voc: _, derived;
    ),
    // Krosta: 23 words (pasta, lista, fiesta, protista, glista, riposta). Like Forma with `ˇ` after each pattern.
    declension!("krosta", 23, "~aˇ", [gender: Feminine], like Forma with "ˇ";
    ),
    // Kąt: 23 words (tarot, terabajt, nawrot, gokart, klamot, andrut). Like Funt, except in 1 cell: acc sg.
    declension!("kąt", 23, "~t", [gender: MasculineInanimate], like Funt;
    acc: "~t", _;
    ),
    // Serce: 22 words (słońce, serce, miejsce, zdrowie, wzgórze, półkole). Like Powietrze, except in 1 cell: gen pl.
    declension!("serce", 22, "~e", [gender: Neuter], like Powietrze;
    gen_: _, "~";
    ),
    // Mołojec: 22 words (mech, strzelec, bywalec, kitajec, mołojec, malec). Like Baranek, except in 2 cells: nom pl, ins sg.
    declension!("mołojec", 22, "~e~", [gender: MasculinePersonal], like Baranek;
    nom: _, "~~y";
    ins: "~~em", _;
    ),
    // Zrąb: 22 words (ząb, rząd, urząd, błąd, dąb, kłąb).
    declension!("zrąb", 22, "~ą~", [gender: MasculineInanimate];
    stem lemma: "~ą~- like obraz";
    stem gen_sg: "~ę~- like obraz";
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
    // Wróbel: 21 words (singel, pudel, wróbel, puzzel, rubel, kumpel). Like Pytel, except in 1 cell: acc sg.
    declension!("wróbel", 21, "~e~", like Pytel;
    acc: "~~a", _;
    ),
    // Szaber: 20 words (koper, sen, ester, alabaster, kaliber, bober). Like Kufer, except in 1 cell: voc pl.
    declension!("szaber", 20, "~e~", [gender: MasculineInanimate], like Kufer;
    stem gen_sg: "~~- like wybór";
    voc: _, derived;
    ),
    // Próg: 20 words (bróg, twaróg, róg, nałóg, głóg, próg). Like Raróg, except in 3 cells: gen sg, acc sg, acc pl.
    declension!("próg", 20, "~ó~", [gender: MasculineInanimate], like Raróg;
    gen_: "~o~u", _;
    acc: "~ó~", derived;
    ),
    // Niemowa: 20 words (abuna, dewa, budda, satrapa, asura, nomada). Like Paliwoda, except in 1 cell: nom pl.
    declension!("niemowa", 20, "~a", [gender: MasculinePersonal], like Paliwoda;
    nom: _, "~owie";
    ),
    // Rzeź: 19 words (piędź, czeladź, rzeź, krawędź, żerdź, kadź).
    declension!("rzeź", 19, "~ź", [gender: Feminine];
    stem lemma: "~ź- like obraz";
    stem gen_sg: "~zi- like przestrzeń";
    voc: _, derived;
    ),
    // Ziarno: 19 words (dno, jarzmo, księstwo, cesarstwo, paserstwo, ziarno). Like Jabłko, except in 2 cells: ins sg, loc sg.
    declension!("ziarno", 19, "~~o", [gender: Neuter], like Jabłko;
    ins: "~~em", _;
    loc: "~~ie", _;
    ),
    // Rezonans: 18 words (glans, romans, seans, rezonans, lans, bilans). Like Obraz, except in 1 cell: nom pl.
    declension!("rezonans", 18, "~", [gender: MasculineInanimate], like Obraz;
    nom: _, "~e";
    ),
    // Złe: 18 words (dobre, złe, młode, pieczyste, babkowate, baldaszkowate). Like Woźny, except in 2 cells: nom pl, voc sg.
    declension!("złe", 18, "~e", [gender: Neuter], like Woźny;
    stem lemma: "~e- like obraz";
    nom: _, "~e";
    voc: "~e", _;
    ),
    // Rozgrywający: 18 words (przewodniczący, budowniczy, służący, potrzebujący, wierzący, początkujący). Like Woźny, except in 1 cell: nom pl.
    declension!("rozgrywający", 18, "~y", [gender: MasculinePersonal], like Woźny;
    nom: _, "~y";
    ),
    // Piętro: 18 words (bistro, metro, srebro, lustro, wiadro, jądro). Like Ziarno, except in 1 cell: loc sg.
    declension!("piętro", 18, "~~o", [gender: Neuter], like Ziarno;
    loc: "~~ze", _;
    ),
    // Warchoł: 18 words (dzięcioł, kwiczoł, warchoł, konował, matoł, wszoł). Like Generał, except in 1 cell: voc pl.
    declension!("warchoł", 18, "~ł", like Generał;
    stem gen_sg: "~- like warchoł";
    voc: _, derived;
    ),
    // Hycel: 18 words (koziorożec, jednorożec, pierdolec, głuszec, dolec, jelec). Like Palec, except in 1 cell: acc sg.
    declension!("hycel", 18, "~e~", like Palec;
    acc: "~~a", _;
    ),
    // Luty: 17 words (prosty, dobry, pierwszy, luty, wewnętrzny, czwarty). Like Woźny, except in 2 cells: nom pl, acc sg.
    declension!("luty", 17, "~y", [gender: MasculineInanimate], like Woźny;
    nom: _, "~e";
    acc: "~y", _;
    ),
    // Król: 15 words (syn, mistrz, widz, tracz, proboszcz, wieszcz). Like Papież, except in 1 cell: voc pl.
    declension!("król", 15, "~", [gender: MasculinePersonal], like Papież;
    stem gen_sg: "~- like król";
    voc: _, derived;
    ),
    // Grodza: 15 words (pomarańcza, szarańcza, olsza, sadza, msza, mysza). Like Moc with `` after each pattern (`a` after ~), except in 2 cells: acc sg, voc sg.
    declension!("grodza", 15, "~a", [gender: Feminine], like Moc with "", "a" after "~";
    acc: "~ę", _;
    voc: "~o", _;
    ),
    // Rajca: 15 words (baca, gazda, męczydusza, jęczydusza, radca, maharadża). Like Przymówca, except in 1 cell: nom pl.
    declension!("rajca", 15, "~a", like Przymówca;
    nom: _, "~owie";
    ),
    // Okno: 15 words (okno, bagno, zimno, drewno, gówno, piękno). Like Ziarno, except in 1 cell: gen pl.
    declension!("okno", 15, "~~o", [gender: Neuter], like Ziarno;
    gen_: _, "~ie~";
    ),
    // Szefowa: 15 words (królowa, teściowa, bratowa, synowa, krawcowa, księgowa). Like Stara, except in 1 cell: voc sg.
    declension!("szefowa", 15, "~a", [gender: Feminine], like Stara;
    voc: "~o", _;
    ),
    // Oskarżony: 15 words (narzeczony, szalony, uczony, wtajemniczony, oskarżony, przełożony).
    declension!("oskarżony", 15, "~o~y", [gender: MasculinePersonal];
    stem lemma: "~o~- like woźny";
    nom: _, "~e~i";
    gen_: "~o~ego", "~o~ych";
    dat: "~o~emu", "~o~ym";
    ins: "~o~ym", "~o~ymi";
    loc: "~o~ym", "~o~ych";
    voc: "~o~y", _;
    ),
    // Krew: 15 words (brew, krew, marchew, jątrew, kotew, konew).
    declension!("krew", 15, "~e~", [gender: Feminine];
    stem lemma: "~e~- like obraz";
    stem gen_sg: "~~i- like przestrzeń";
    voc: _, derived;
    ),
    // Noga: 15 words (droga, noga, stonoga, ostroga, hulajnoga, pożoga).
    declension!("noga", 15, "~oga", [gender: Feminine];
    stem lemma: "~og- like babka";
    nom: _, "~ogi";
    gen_: "~ogi", "~óg";
    dat: "~odze", "~ogom";
    ins: "~ogą", "~ogami";
    loc: "~odze", "~ogach";
    voc: "~ogo", _;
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
    // Żagiew: 14 words (rzodkiew, brukiew, cerkiew, chorągiew, łagiew, stągiew).
    declension!("żagiew", 14, "~~ew", [gender: Feminine];
    stem lemma: "~~ew- like obraz";
    stem gen_sg: "~w~- like przestrzeń";
    voc: _, derived;
    ),
    // Nożyce: 14 words (stalle, ludzie, spodnie, grzybienie, grabie, konopie). Like Peryferie, except in 1 cell: gen pl.
    declension!("nożyce", 14, "~e", like Peryferie;
    gen_: _, "~";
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
    // Łoś: 13 words (piękniś, żonkoś, trefniś, truś, ptyś, przydaś). Like Foryś, except in 1 cell: gen pl.
    declension!("łoś", 13, "~ś", like Foryś;
    gen_: _, "~si";
    ),
    // Mały: 13 words (złoty, zielony, mały, gniady, strzemienny, schabowy). Like Woźny, except in 2 cells: nom pl, acc pl.
    declension!("mały", 13, "~y", like Woźny;
    nom: _, "~e";
    acc: _, "~e";
    ),
    // Ramię: 13 words (imię, ramię, siemię, plemię, strzemię, wymię).
    declension!("ramię", 13, "~ę", [gender: Neuter];
    stem lemma: "~ę- like obraz";
    nom: _, "~ona";
    gen_: "~enia", "~on";
    dat: "~eniu", "~onom";
    ins: "~eniem", "~onami";
    loc: "~eniu", "~onach";
    voc: "~ę", _;
    ),
    // Dynia: 13 words (kania, dynia, kopalnia, drukarnia, brzoskwinia, świnia). Like Ksieni, except in 1 cell: voc sg.
    declension!("dynia", 13, "~nia", [gender: Feminine], like Ksieni;
    stem lemma: "~ni- like babka";
    voc: "~nio", _;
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
    // Mamusia: 13 words (mamusia, córusia, szwaczusia, wnusia, kaczusia, żartownisia). Like Foryś, except in 5 cells: gen sg, gen pl, dat sg, ins sg, loc sg.
    declension!("mamusia", 13, "~sia", [gender: Feminine], like Foryś;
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
    // Odpowiedź: 12 words (odpowiedź, miedź, spowiedź, podpowiedź, zapowiedź, więź). Like Rzeź, except in 1 cell: nom pl.
    declension!("odpowiedź", 12, "~ź", [gender: Feminine], like Rzeź;
    nom: _, "~zi";
    ),
    // Studio: 12 words (radio, trio, adagio, studio, patio, polio). Like Piec with `` after each pattern (`o` after ~), except in 3 cells: nom pl, dat sg, voc sg.
    declension!("studio", 12, "~o", [gender: Neuter], like Piec with "", "o" after "~";
    nom: _, "~a";
    dat: "~u", _;
    voc: "~o", _;
    ),
    // Chorąży: 12 words (motorniczy, krojczy, łowczy, leśniczy, podchorąży, chorąży). Like Woźny, except in 1 cell: nom pl.
    declension!("chorąży", 12, "~y", [gender: MasculinePersonal], like Woźny;
    nom: _, "~owie";
    ),
    // Łosoś: 12 words (łosoś, łoś, struś, ryś, kapuś, dzidziuś). Like Gospodarz with `ˇ` after each pattern, except in 1 cell: gen pl.
    declension!("łosoś", 12, "~ˇ", like Gospodarz with "ˇ";
    gen_: _, "~iˇ";
    ),
    // Usta: 12 words (lata, usta, niebiosa, wrota, akta, żniwa). Like Preliminaria, except in 1 cell: voc pl.
    declension!("usta", 12, "~a", [gender: Neuter], like Preliminaria;
    stem gen_sg: "~- like usta";
    voc: _, derived;
    ),
    // Kiła: 11 words (popijała, gaduła, jąkała, świszczypała, bajduła, bazgrała). Like Warchoł, except in 4 cells: gen sg, dat sg, ins sg, voc sg.
    declension!("kiła", 11, "~ła", [gender: MasculinePersonal], like Warchoł;
    stem lemma: "~ł- like babka";
    gen_: "~ły", _;
    dat: "~le", _;
    ins: "~łą", _;
    voc: "~ło", _;
    ),
    // Nieumarły: 11 words (nieumarły, były, biegły, zmarły, umarły, ocalały).
    declension!("nieumarły", 11, "~ły", [gender: MasculinePersonal];
    stem lemma: "~ł- like woźny";
    nom: _, "~li";
    gen_: "~łego", "~łych";
    dat: "~łemu", "~łym";
    ins: "~łym", "~łymi";
    loc: "~łym", "~łych";
    voc: "~ły", _;
    ),
    // Bańka: 11 words (bańka, mańka, opieńka, córeńka, babuleńka, rybeńka).
    declension!("bańka", 11, "~ńka", [gender: Feminine];
    stem lemma: "~ńk- like babka";
    nom: _, "~ńki";
    gen_: "~ńki", "~niek";
    dat: "~ńce", "~ńkom";
    ins: "~ńką", "~ńkami";
    loc: "~ńce", "~ńkach";
    voc: "~ńko", _;
    ),
    // Krąg: 11 words (gołąb, jastrząb, krąg, okrąg, widnokrąg, ląg). Like Zrąb, except in 4 cells: nom pl, ins sg, loc sg, voc sg.
    declension!("krąg", 11, "~ą~", like Zrąb;
    nom: _, "~ę~i";
    ins: "~ę~iem", _;
    loc: "~ę~u", _;
    voc: "~ę~u", _;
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
    // Kicia: 10 words (kicia, matusia, córcia, skromnisia, cizia, dzidzia). Like Różnica, except in 4 cells: gen sg, dat sg, loc sg, voc sg.
    declension!("kicia", 10, "~a", like Różnica;
    gen_: "~", _;
    dat: "~", _;
    loc: "~", _;
    voc: "~u", _;
    ),
    // Kopeć: 10 words (płeć, kapeć, kopeć, wiecheć, papeć, urwipołeć). Like Życie, except in 1 cell: voc pl.
    declension!("kopeć", 10, "~eć", like Życie;
    stem lemma: "~eć- like obraz";
    stem gen_sg: "~ci- like grzebień";
    voc: _, derived;
    ),
    // Giez: 10 words (pies, owies, szwagier, kieł, węgieł, giez). Like Chrystusowiec, except in 2 cells: loc sg, voc sg.
    declension!("giez", 10, "~ie~", like Chrystusowiec;
    loc: "~~ie", _;
    voc: "~~ie", _;
    ),
    // Wiciądz: 10 words (mąż, wąż, gałąź, ksiądz, żołądź, uprząż). Like Krąg, except in 2 cells: acc sg, voc pl.
    declension!("wiciądz", 10, "~ą~", like Krąg;
    stem gen_sg: "~ę~- like garniec";
    acc: "~ę~a", _;
    voc: _, derived;
    ),
    // Chudzina: 10 words (szewczyna, lekarzyna, pisarzyna, safanduła, literacina, pijaczyna). Like Forma, except in 1 cell: acc pl.
    declension!("chudzina", 10, "~a", like Forma;
    acc: _, "~y";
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
    // Kuluary: 9 words (dżinsy, kalesony, fory, otręby, legginsy, kuluary). Like Gody, except in 1 cell: acc pl.
    declension!("kuluary", 9, "~y", like Gody;
    acc: _, "~y";
    ),
    // Sunia: 9 words (niania, babunia, mamunia, córunia, kiciunia, niunia). Like Dynia, except in 2 cells: gen pl, voc sg.
    declension!("sunia", 9, "~nia", [gender: Feminine], like Dynia;
    gen_: _, "~ń|~ni";
    voc: "~niu", _;
    ),
    // Sypialny: 9 words (ręczny, osobowy, karny, pospieszny, dostateczny, celujący). Like Luty, except in 1 cell: acc pl.
    declension!("sypialny", 9, "~y", [gender: MasculinePersonal], like Luty;
    acc: _, "~e";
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
    // Celt: 9 words (celt, swat, arat, kopt, bałt, chwat). Like Patron with `ˇ` after each pattern.
    declension!("celt", 9, "~ˇ", [gender: MasculinePersonal], like Patron with "ˇ";
    ),
    // Ukrainiec: 9 words (siostrzeniec, słoweniec, ukrainiec, jeniec, wygnaniec, zasraniec). Like Posłaniec, except in 1 cell: voc sg.
    declension!("ukrainiec", 9, "~nie~", like Posłaniec;
    voc: "~ń~u|~ń~ze", _;
    ),
    // Trójliść: 9 words (liść, kić, śmieć, rupieć, nibyliść, papuć). Like Kopeć.
    declension!("trójliść", 9, "~ć", [gender: MasculineInanimate], like Kopeć;
    stem lemma: "~ć- like obraz";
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
    // Ucho: 8 words (dobro, płuco, lico, ranczo, ponczo, andrusisko). Like Drzewo, except in 1 cell: loc sg.
    declension!("ucho", 8, "~o", [gender: Neuter], like Drzewo;
    loc: "~u", _;
    ),
    // Bóbr: 8 words (potwór, stwór, upiór, białopiór, głodomór, wypiór). Like Wybór, except in 2 cells: gen sg, acc sg.
    declension!("bóbr", 8, "~ó~", like Wybór;
    gen_: "~o~a", _;
    acc: "~o~a", _;
    ),
    // Igła: 8 words (mgła, cegła, igła, ćwikła, stroigła, jagła). Like Kiła, except in 1 cell: gen pl.
    declension!("igła", 8, "~ła", [gender: Feminine], like Kiła;
    gen_: _, "~ieł";
    ),
    // Druga: 8 words (druga, ruska, szkocka, hawajska, kochaniutka, kochanieńka).
    declension!("druga", 8, "~a", [gender: Feminine];
    nom: "~a", "~ie";
    gen_: "~iej", "~ich";
    dat: "~iej", "~im";
    acc: "~ą", _;
    ins: "~ą", "~imi";
    loc: "~iej", "~ich";
    voc: "~a", _;
    ),
    // Lelek: 8 words (lelek, kopciuszek, zimorodek, pajączek, truposzczaczek, ufoludek). Like Baranek, except in 1 cell: voc pl.
    declension!("lelek", 8, "~e~", like Baranek;
    stem gen_sg: "~~- like konik";
    voc: _, derived;
    ),
    // Łaziec: 8 words (guziec, jeździec, pełziec, brodziec, łaziec, chudziec).
    declension!("łaziec", 8, "~zie~";
    stem gen_sg: "~ź~- like garniec";
    nom: "~zie~", _;
    acc: "~ź~a", _;
    voc: _, derived;
    ),
    // Gusła: 8 words (uszka, latka, żarna, drwa, gusła, patrzydła). Like Sanki, except in 2 cells: nom sg, nom pl.
    declension!("gusła", 8, "~~a", [gender: Neuter], like Sanki;
    nom: "~~a", "~~a";
    ),
    // Andrzejki: 8 words (drzwiczki, heheszki, pierzaczki, skubaczki, obieraczki, niesnaski). Like Sanki, except in 1 cell: acc pl.
    declension!("andrzejki", 8, "~~i", like Sanki;
    acc: _, "~~i";
    ),
    // Finanse: 8 words (dzieje, plewowce, finanse, pradzieje, ambaje, podwoje). Like Peryferie, except in 1 cell: gen pl.
    declension!("finanse", 8, "~e", [gender: MasculineInanimate], like Peryferie;
    gen_: _, "~ów";
    ),
    // Kleszcz: 8 words (nietoperz, kanibal, kleszcz, przeżuwacz, torbacz, cwel). Like Gospodarz, except in 1 cell: voc pl.
    declension!("kleszcz", 8, "~", like Gospodarz;
    stem gen_sg: "~- like kleszcz";
    voc: _, derived;
    ),
    // Ożóg: 8 words (nóż, pieróg, ożóg, trójnóg, dwójnóg, mórg). Like Próg, except in 1 cell: voc pl.
    declension!("ożóg", 8, "~ó~", [gender: MasculineInanimate], like Próg;
    stem gen_sg: "~o~- like język";
    voc: _, derived;
    ),
    // Szew: 8 words (bez, len, ocet, półwysep, szew, poczet). Like Szaber, except in 1 cell: voc pl.
    declension!("szew", 8, "~e~", [gender: MasculineInanimate], like Szaber;
    stem gen_sg: "~~- like obraz";
    voc: _, derived;
    ),
    // Drożdże: 7 words (nosze, kleszcze, grosze, haszcze, chaszcze, dźwierze). Like Peryferie, except in 1 cell: gen pl.
    declension!("drożdże", 7, "~e", like Peryferie;
    gen_: _, "~y";
    ),
    // Łabędź: 7 words (łabędź, niedźwiedź, śledź, jaź, witeź, żołędź). Like Rzeź, except in 2 cells: acc sg, voc pl.
    declension!("łabędź", 7, "~ź", like Rzeź;
    stem gen_sg: "~zi- like grzebień";
    acc: "~zia", _;
    voc: _, derived;
    ),
    // Perła: 7 words (pchła, jodła, miotła, perła, modła, wobła). Like Kiła, except in 1 cell: gen pl.
    declension!("perła", 7, "~ła", [gender: Feminine], like Kiła;
    gen_: _, "~eł";
    ),
    // Pożerca: 7 words (mięsożerca, roślinożerca, padlinożerca, liściożerca, trupożerca, mrówkożerca). Like Przymówca, except in 1 cell: acc pl.
    declension!("pożerca", 7, "~a", like Przymówca;
    acc: _, "~y";
    ),
    // Nomada: 7 words (monarcha, oligarcha, patriarcha, hierarcha, równiacha, autarcha). Like Niemowa, except in 2 cells: dat sg, loc sg.
    declension!("nomada", 7, "~a", [gender: MasculinePersonal], like Niemowa;
    dat: "~zie", _;
    loc: "~zie", _;
    ),
    // Modrzew: 7 words (modrzew, korab, chlebuś, pikuś, żąp, źreb). Like Żółw, except in 1 cell: acc sg.
    declension!("modrzew", 7, "~", [gender: MasculineInanimate], like Żółw;
    acc: "~", _;
    ),
    // Boć: 7 words (gość, cieć, kmieć, turkuć, boć, berbeć). Like Trójliść, except in 1 cell: acc sg.
    declension!("boć", 7, "~ć", like Trójliść;
    acc: "~cia", _;
    ),
    // Pole: 6 words (pole, morze, zboże, łoże, złoże, biopole). Like Tępogłów, except in 5 cells: nom pl, gen pl, dat sg, loc sg, voc sg.
    declension!("pole", 6, "~o~e", [gender: Neuter], like Tępogłów;
    stem lemma: "~o~e- like obraz";
    nom: _, "~o~a";
    gen_: _, "~ó~";
    dat: "~o~u", _;
    loc: "~o~u", _;
    voc: "~o~e", _;
    ),
    // Fax: 6 words (appendix, fax, boombox, telefax, duralex, januszex).
    declension!("fax", 6, "~x", [gender: MasculineInanimate];
    stem lemma: "~x- like obraz";
    stem gen_sg: "~ks- like obraz";
    voc: _, derived;
    ),
    // Szpenio: 6 words (facio, piesio, pysio, pedzio, szpenio, dziadulo). Like Papież with `` after each pattern (`o` after ~).
    declension!("szpenio", 6, "~o", like Papież with "", "o" after "~";
    ),
    // Kapo: 6 words (maestro, kapo, tato, romeo, bambo, wykidajło). Like Patron with `` after each pattern (`o` after ~), except in 1 cell: voc sg.
    declension!("kapo", 6, "~o", [gender: MasculinePersonal], like Patron with "", "o" after "~";
    voc: "~o", _;
    ),
    // Wzorzec: 6 words (marzec, dworzec, proporzec, kobierzec, wzorzec, korzec). Like Garniec.
    declension!("wzorzec", 6, "~ze~", [gender: MasculineInanimate], like Garniec;
    stem lemma: "~ze~- like obraz";
    ),
    // Lagier: 6 words (cukier, bunkier, łagier, ugier, lukier, lagier). Like Szaber.
    declension!("lagier", 6, "~ie~", [gender: MasculineInanimate], like Szaber;
    stem lemma: "~ie~- like obraz";
    ),
    // Piekło: 6 words (piekło, szkło, śmigło, sprzęgło, ponikło, cięgło). Like Gardło, except in 1 cell: gen pl.
    declension!("piekło", 6, "~ło", [gender: Neuter], like Gardło;
    gen_: _, "~ieł";
    ),
    // Cygan: 6 words (cygan, krajan, hiszpan, młodzian, zakrystian, białodrzew). Like Baran, except in 1 cell: nom pl.
    declension!("cygan", 6, "~", like Baran;
    nom: _, "~ie";
    ),
    // Cielec: 6 words (nosorożec, wyjec, krogulec, tęgoryjec, ryjec, cielec). Like Jaźwiec, except in 1 cell: nom sg.
    declension!("cielec", 6, "~e~", like Jaźwiec;
    nom: "~e~", _;
    ),
    // Gródź: 6 words (powódź, łódź, gwóźdź, gródź, młódź, zaródź).
    declension!("gródź", 6, "~ó~ź";
    stem lemma: "~ó~ź- like obraz";
    stem gen_sg: "~o~zi- like przestrzeń";
    voc: _, derived;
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
    // Rożen: 6 words (lew, łeb, mrówkolew, bochen, rożen, świren). Like Szew, except in 1 cell: gen sg.
    declension!("rożen", 6, "~e~", like Szew;
    gen_: "~~a", _;
    ),
    // Kolega: 6 words (kolega, sługa, włóczęga, wardęga, wyga, mordęga). Like Łazęga, except in 1 cell: nom pl.
    declension!("kolega", 6, "~ga", like Łazęga;
    nom: _, "~dzy";
    ),
    // Stary: 5 words (bury, stary, czarnoskóry, wikary, czerwonoskóry). Like Woźny, except in 1 cell: nom pl.
    declension!("stary", 5, "~y", [gender: MasculinePersonal], like Woźny;
    nom: _, "~zy";
    ),
    // Jaśniepani: 5 words (pani, jaśniepani, acani, acpani, asani). Like Ksieni, except in 2 cells: acc sg, voc sg.
    declension!("jaśniepani", 5, "~ni", [gender: Feminine], like Ksieni;
    acc: "~nią", _;
    voc: "~ni|~nie|~ń", _;
    ),
    // Paznokieć: 5 words (paznokieć, łokieć, kłykieć, dziegieć, knykieć).
    declension!("paznokieć", 5, "~~eć", [gender: MasculineInanimate];
    stem lemma: "~~eć- like obraz";
    stem gen_sg: "~c~- like grzebień";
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
    // Węzeł: 5 words (węzeł, gruzeł, hydrowęzeł, guzeł, radiowęzeł).
    declension!("węzeł", 5, "~zeł", [gender: MasculineInanimate];
    stem lemma: "~zeł- like obraz";
    nom: _, "~zły";
    gen_: "~zła", "~złów";
    dat: "~złowi", "~złom";
    ins: "~złem", "~złami";
    loc: "~źle", "~złach";
    voc: "~źle", _;
    ),
    // Chochoł: 5 words (migdał, chochoł, fioł, dziewięćsił, giczoł). Like Warchoł, except in 1 cell: acc sg.
    declension!("chochoł", 5, "~ł", [gender: MasculineInanimate], like Warchoł;
    acc: "~ł", _;
    ),
    // Męczybuła: 5 words (gęgała, gamuła, męczybuła, niezguła, rykała). Like Kiła, except in 2 cells: nom pl, gen pl.
    declension!("męczybuła", 5, "~ła", [gender: MasculinePersonal], like Kiła;
    nom: _, "~łowie|~ły";
    gen_: _, "~łów|~ł";
    ),
    // Sztuciec: 5 words (czyściec, sztuciec, kościec, gościec, króciec).
    declension!("sztuciec", 5, "~~iec", [gender: MasculineInanimate];
    stem lemma: "~~iec- like obraz";
    stem gen_sg: "~ć~- like garniec";
    voc: _, derived;
    ),
    // Hasło: 5 words (masło, krzesło, wiosło, hasło, koromysło). Like Gardło with `ˇ` after each pattern.
    declension!("hasło", 5, "~łoˇ", [gender: Neuter], like Gardło with "ˇ";
    ),
    // Topór: 5 words (topór, kościół, śpiwór, wór, ozór). Like Wybór, except in 1 cell: gen sg.
    declension!("topór", 5, "~ó~", [gender: MasculineInanimate], like Wybór;
    gen_: "~o~a", _;
    ),
    // Roczeń: 5 words (uczeń, dureń, truteń, ślepień, roczeń). Like Jeleń.
    declension!("roczeń", 5, "~eń", like Jeleń;
    stem lemma: "~- like uczeń";
    ),
    // Kozodój: 5 words (bóg, wróg, wódz, kozodój, półbóg). Like Tępogłów, except in 1 cell: voc pl.
    declension!("kozodój", 5, "~ó~", [gender: MasculinePersonal], like Tępogłów;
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
    // Czech: 4 words (czech, włoch, mnich, wołoch).
    declension!("czech", 4, "~ch", [gender: MasculinePersonal];
    stem lemma: "~ch- like gospodarz";
    nom: _, "~si";
    gen_: "~cha", "~chów";
    dat: "~chowi", "~chom";
    ins: "~chem", "~chami";
    loc: "~chu", "~chach";
    voc: "~chu", _;
    ),
    // Matrix: 4 words (matrix, pontifex, quincunx, xbox). Like Fax, except in 1 cell: gen sg.
    declension!("matrix", 4, "~x", like Fax;
    gen_: "~ksa", _;
    ),
    // Pismo: 4 words (pismo, czasopismo, dziejopismo, rękopismo).
    declension!("pismo", 4, "~s~o", [gender: Neuter];
    stem lemma: "~s~o- like obraz";
    nom: _, "~s~a";
    gen_: "~s~a", "~s~";
    dat: "~s~u", "~s~om";
    ins: "~s~em", "~s~ami";
    loc: "~ś~ie", "~s~ach";
    voc: "~s~o", _;
    ),
    // Krzesany: 4 words (czerwony, spalony, leszy, krzesany). Like Woźny, except in 1 cell: nom pl.
    declension!("krzesany", 4, "~y", like Woźny;
    nom: _, "~e";
    ),
    // Tragi: 4 words (tragi, zwłoki, banialuki, szczypczyki). Like Stosunki, except in 1 cell: gen pl.
    declension!("tragi", 4, "~i", like Stosunki;
    gen_: _, "~";
    ),
    // Pierś: 4 words (pierś, gęś, miedziopierś, nurogęś). Like Mamusia, except in 1 cell: voc pl.
    declension!("pierś", 4, "~ś", [gender: Feminine], like Mamusia;
    stem lemma: "~ś- like obraz";
    stem gen_sg: "~si- like sieć";
    voc: _, derived;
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
    // Kejter: 4 words (laufer, koliber, sylwester, kejter). Like Kufer, except in 1 cell: acc sg.
    declension!("kejter", 4, "~e~", [gender: MasculineAnimate], like Kufer;
    acc: "~~a", _;
    ),
    // Amerykanin: 4 words (amerykanin, meksykanin, afroamerykanin, augustianin). Like Gorzowianin, except in 1 cell: gen pl.
    declension!("amerykanin", 4, "~in", [gender: MasculinePersonal], like Gorzowianin;
    gen_: _, "~ów";
    ),
    // Pieszy: 4 words (pieszy, starszy, tutejszy, podczaszy).
    declension!("pieszy", 4, "~zy", [gender: MasculinePersonal];
    stem lemma: "~z- like woźny";
    nom: _, "~i";
    gen_: "~zego", "~zych";
    dat: "~zemu", "~zym";
    ins: "~zym", "~zymi";
    loc: "~zym", "~zych";
    voc: "~zy", _;
    ),
    // Córuś: 4 words (oś, matuś, córuś, przycieś). Like Pierś, except in 1 cell: voc pl.
    declension!("córuś", 4, "~ś", [gender: Feminine], like Pierś;
    stem gen_sg: "~si- like przestrzeń";
    voc: _, derived;
    ),
    // Księga: 4 words (przysięga, księga, xięga, zaprzysięga).
    declension!("księga", 4, "~ęga", [gender: Feminine];
    stem lemma: "~ęg- like babka";
    nom: _, "~ęgi";
    gen_: "~ęgi", "~ąg";
    dat: "~ędze", "~ęgom";
    ins: "~ęgą", "~ęgami";
    loc: "~ędze", "~ęgach";
    voc: "~ęgo", _;
    ),
    // Krabołów: 4 words (dziób, wygwizdów, krabołów, wydmuchów). Like Obóz, except in 1 cell: gen sg.
    declension!("krabołów", 4, "~ó~", [gender: MasculineInanimate], like Obóz;
    gen_: "~o~a", _;
    ),
    // Przychodzień: 4 words (grudzień, dzień, przechodzień, przychodzień).
    declension!("przychodzień", 4, "~z~eń";
    stem gen_sg: "~n~- like garniec";
    nom: "~z~eń", _;
    acc: "~n~a", _;
    voc: _, derived;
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
    // Cakiel: 4 words (bargiel, kukiel, pingiel, cakiel). Like Figiel, except in 1 cell: acc sg.
    declension!("cakiel", 4, "~ie~", [gender: MasculineAnimate], like Figiel;
    acc: "~~a", _;
    ),
    // Grzebuła: 4 words (obrzępała, grzebała, grzebuła, guzdrała). Like Kiła, except in 2 cells: gen pl, voc pl.
    declension!("grzebuła", 4, "~ła", [gender: MasculinePersonal], like Kiła;
    gen_: _, "~łów|~ł";
    voc: _, "~łowie|~ły";
    ),
    // Homarzec: 4 words (nurzec, dwuparzec, skorzec, homarzec). Like Hycel, except in 1 cell: nom sg.
    declension!("homarzec", 4, "~ze~", [gender: MasculineAnimate], like Hycel;
    nom: "~ze~", _;
    ),
    // Koleżka: 4 words (koleżka, batiuszka, skurczypałka, wędzikiszka). Like Władyka, except in 1 cell: nom pl.
    declension!("koleżka", 4, "~ka", [gender: MasculinePersonal], like Władyka;
    nom: _, "~kowie";
    ),
    // Toinowate: 4 words (wszystkie, toinowate, błonkoskrzydłe, niewymowne). Like Peryferie, except in 5 cells: gen pl, dat pl, acc pl, ins pl, loc pl.
    declension!("toinowate", 4, "~e", like Peryferie;
    gen_: _, "~ych";
    dat: _, "~ym";
    acc: _, "~e";
    ins: _, "~ymi";
    loc: _, "~ych";
    ),
    // Niecnota: 4 words (satelita, niecnota, skarżypyta, skarżypięta). Like Forma with `ˇ` after each pattern (`ówˇ` after ~).
    declension!("niecnota", 4, "~aˇ", [gender: MasculinePersonal], like Forma with "ˇ", "ówˇ" after "~";
    ),
    // Sierpień: 4 words (sierpień, pień, stopień, ropień). Like Soczeń with `ˇ` after each pattern.
    declension!("sierpień", 4, "~eńˇ", [gender: MasculineInanimate], like Soczeń with "ˇ";
    ),
    // Bryś: 4 words (karaś, obwieś, homoś, bryś). Like Łoś, except in 1 cell: acc pl.
    declension!("bryś", 4, "~ś", like Łoś;
    acc: _, "~sie";
    ),
    // Mms: 4 words (sms, dj, vip, mms). Like Gps, except in 2 cells: gen sg, acc sg.
    declension!("mms", 4, "~", like Gps;
    gen_: "~-a|~-u", _;
    acc: "~-a|~", _;
    ),
    // Chłop: 4 words (kat, acan, chłop, acpan). Like Ekonom, except in 1 cell: dat sg.
    declension!("chłop", 4, "~", [gender: MasculinePersonal], like Ekonom;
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
    // Trance: 4 words (trance, breakdance, pro-choice, eurodance). Like Hardcore.
    declension!("trance", 4, "~c~", [gender: MasculineInanimate], like Hardcore;
    stem lemma: "~c~- like obraz";
    stem gen_sg: "~si~- like hardcore";
    ),
    // Kuchnia: 3 words (pusia, buzia, trusia). Like Kicia, except in 1 cell: voc sg.
    declension!("kuchnia", 3, "~a", like Kicia;
    voc: "~o", _;
    ),
    // Ogień: 3 words (ogień, baniopień, rówień). Like Przychodzień, except in 1 cell: gen pl.
    declension!("ogień", 3, "~~eń", like Przychodzień;
    stem lemma: "~~eń- like obraz";
    gen_: _, "~n~";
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
    // Media: 3 words (media, multimedia, varsaviana). Like Preliminaria, except in 1 cell: voc pl.
    declension!("media", 3, "~a", like Preliminaria;
    stem gen_sg: "~- like media";
    voc: _, derived;
    ),
    // Akonto: 3 words (divertimento, akonto, dyskonto). Like Agent, except in 4 cells: nom pl, gen pl, dat sg, voc sg.
    declension!("akonto", 3, "~to", [gender: Neuter], like Agent;
    stem lemma: "~to- like obraz";
    nom: _, "~ta";
    gen_: _, "~et";
    dat: "~tu", _;
    voc: "~to", _;
    ),
    // Brzdąc: 3 words (truposz, brzdąc, raciądz). Like Papież, except in 1 cell: voc pl.
    declension!("brzdąc", 3, "~", [gender: MasculinePersonal], like Papież;
    stem gen_sg: "~- like jaźwiec";
    voc: _, derived;
    ),
    // Łupień: 3 words (skupień, szkarłupień, łupień). Like Ogień, except in 1 cell: acc sg.
    declension!("łupień", 3, "~~eń", like Ogień;
    acc: "~n~a", _;
    ),
    // Sosna: 3 words (wiosna, brosma, sosna). Like Pismo, except in 5 cells: nom pl, gen sg, gen pl, dat sg, ins sg.
    declension!("sosna", 3, "~s~a", [gender: Feminine], like Pismo;
    stem lemma: "~s~- like babka";
    nom: _, "~s~y";
    gen_: "~s~y", "~se~";
    dat: "~ś~ie", _;
    ins: "~s~ą", _;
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
    // Miesiąc: 3 words (miesiąc, pieniądz, tysiąc).
    declension!("miesiąc", 3, "~ą~", [gender: MasculineInanimate];
    stem lemma: "~ą~- like obraz";
    nom: _, "~ą~e";
    gen_: "~ą~a", "~ę~y";
    dat: "~ą~owi", "~ą~om";
    ins: "~ą~em", "~ą~ami";
    loc: "~ą~u", "~ą~ach";
    voc: "~ą~u", _;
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
    // Rup: 3 words (gap, rup, kurp). Like Żółw, except in 1 cell: voc pl.
    declension!("rup", 3, "~", like Żółw;
    stem gen_sg: "~i- like garniec";
    voc: _, derived;
    ),
    // Cudo: 3 words (dildo, cudo, kupido). Like Studio, except in 1 cell: loc sg.
    declension!("cudo", 3, "~o", like Studio;
    loc: "~zie", _;
    ),
    // Słoń: 3 words (słoń, szerszeń, nicień). Like Jeleń, except in 1 cell: acc pl.
    declension!("słoń", 3, "~ń", like Jeleń;
    acc: _, "~nie";
    ),
    // Coś: 3 words (coś, cokolwiek, cośkolwiek). Like Hardcore, except in 5 cells: gen sg, dat sg, ins sg, loc sg, voc sg.
    declension!("coś", 3, "~o~", [gender: Neuter], like Hardcore;
    stem lemma: "~o~- like obraz";
    gen_: "~zego~", _;
    dat: "~zemu~", _;
    ins: "~zym~", _;
    loc: "~zym~", _;
    voc: "~o~", _;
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
    // Dłoń: 3 words (dłoń, skroń, toń). Like Przestrzeń, except in 1 cell: ins pl.
    declension!("dłoń", 3, "~ń", [gender: Feminine], like Przestrzeń;
    ins: _, "~ńmi|~niami";
    ),
    // Przedwieć: 3 words (zięć, teść, przedwieć). Like Boć, except in 1 cell: voc pl.
    declension!("przedwieć", 3, "~ć", [gender: MasculinePersonal], like Boć;
    stem gen_sg: "~ci- like król";
    voc: _, derived;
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
    // Oryl: 3 words (pedryl, acefal, oryl). Like Król, except in 1 cell: gen pl.
    declension!("oryl", 3, "~", [gender: MasculinePersonal], like Król;
    gen_: _, "~i|~ów";
    ),
    // Ociec: 3 words (kosaciec, ociec, kiściec). Like Sztuciec, except in 1 cell: acc sg.
    declension!("ociec", 3, "~~iec", like Sztuciec;
    acc: "~ć~a", _;
    ),
    // Jegier: 3 words (węgier, kwakier, jegier). Like Arbiter, except in 1 cell: nom sg.
    declension!("jegier", 3, "~ie~", [gender: MasculinePersonal], like Arbiter;
    nom: "~ie~", _;
    ),
    // Karzeł: 3 words (orzeł, karzeł, toporzeł). Like Warchoł, except in 1 cell: nom sg.
    declension!("karzeł", 3, "~zeł", [gender: MasculineAnimate], like Warchoł;
    nom: "~zeł", _;
    ),
    // Jedwab: 3 words (jedwab, szczaw, półjedwab). Like Modrzew, except in 2 cells: gen sg, gen pl.
    declension!("jedwab", 3, "~", [gender: MasculineInanimate], like Modrzew;
    gen_: "~iu", "~i|~iów";
    ),
    // Kwadrans: 3 words (pasjans, kwadrans, kontredans). Like Nos, except in 1 cell: nom pl.
    declension!("kwadrans", 3, "~", like Nos;
    nom: _, "~e|~y";
    ),
    // Dziewosłąb: 3 words (jarząb, rogoząb, dziewosłąb). Like Zrąb, except in 2 cells: gen sg, acc sg.
    declension!("dziewosłąb", 3, "~ą~", like Zrąb;
    gen_: "~ę~a", _;
    acc: "~ę~a", _;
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
    // Ludź: 3 words (kniaź, paź, ludź). Like Łabędź, except in 1 cell: voc pl.
    declension!("ludź", 3, "~ź", [gender: MasculinePersonal], like Łabędź;
    stem gen_sg: "~zi- like garniec";
    voc: _, derived;
    ),
    // Misio: 3 words (misio, brysio, hipcio). Like Brzdąc with `` after each pattern (`o` after ~).
    declension!("misio", 3, "~o", like Brzdąc with "", "o" after "~";
    ),
    // Opój: 3 words (podwój, opój, darmostój). Like Pokój, except in 2 cells: gen sg, acc sg.
    declension!("opój", 3, "~ój", like Pokój;
    gen_: "~oja", _;
    acc: "~oja", _;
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
