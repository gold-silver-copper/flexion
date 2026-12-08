//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~r`, `blauer`: the stem and `r`). A stem in two pieces (`~a~`, `einsatz`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a declension whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~ˇ`: `impressum`).

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem sg: \"~- like platte\"`: the slot's cells are `platte`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, pl)
/// `gen_` (sg, pl)
/// `dat` (sg, pl)
/// `acc` (sg, pl)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem sg: $s0:tt;)?
     $(stem pl: $s1:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(gen_: $c2:tt, $c3:tt;)?
     $(dat: $c4:tt, $c5:tt;)?
     $(acc: $c6:tt, $c7:tt;)?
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

/// What a declension adds after each pattern of the one it is like (`with "~", "~e" after "ä"`: `~`, or `~e`
/// where that pattern ends in `ä`).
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
    /// Like `platte`: 45,633 words.
    Platte,
    /// Like `lager`: 21,992 words.
    Lager,
    /// Like `tag`: 16,583 words.
    Tag,
    /// Like `stein`: 8,588 words.
    Stein,
    /// Like `hündin`: 7,329 words.
    Hündin,
    /// Like `kanon`: 5,939 words.
    Kanon,
    /// Like `einsatz`: 4,974 words.
    Einsatz,
    /// Like `leben`: 4,155 words.
    Leben,
    /// Like `minderung`: 3,987 words.
    Minderung,
    /// Like `pilot`: 2,178 words.
    Pilot,
    /// Like `fuchs`: 2,004 words.
    Fuchs,
    /// Like `band`: 1,797 words.
    Band,
    /// Like `hausgenosse`: 1,323 words.
    Hausgenosse,
    /// Like `action`: 1,310 words.
    Action,
    /// Like `bild`: 1,195 words.
    Bild,
    /// Like `scham`: 1,151 words.
    Scham,
    /// Like `korb`: 1,014 words.
    Korb,
    /// Like `blauer`: 991 words.
    Blauer,
    /// Like `langohr`: 971 words.
    Langohr,
    /// Like `leuchtkraft`: 910 words.
    Leuchtkraft,
    /// Like `loch`: 605 words.
    Loch,
    /// Like `impressum`: 581 words.
    Impressum,
    /// Like `wurm`: 565 words.
    Wurm,
    /// Like `kasten`: 517 words.
    Kasten,
    /// Like `linke`: 505 words.
    Linke,
    /// Like `anhang`: 452 words.
    Anhang,
    /// Like `kunst`: 442 words.
    Kunst,
    /// Like `zerwürfnis`: 439 words.
    Zerwürfnis,
    /// Like `lava`: 419 words.
    Lava,
    /// Like `ohr`: 411 words.
    Ohr,
    /// Like `chauvinismus`: 385 words.
    Chauvinismus,
    /// Like `auge`: 374 words.
    Auge,
    /// Like `rom`: 361 words.
    Rom,
    /// Like `hammer`: 314 words.
    Hammer,
    /// Like `klimax`: 214 words.
    Klimax,
    /// Like `zirkus`: 210 words.
    Zirkus,
    /// Like `name`: 205 words.
    Name,
    /// Like `zentrum`: 193 words.
    Zentrum,
    /// Like `boden`: 179 words.
    Boden,
    /// Like `spielmaterial`: 174 words.
    Spielmaterial,
    /// Like `bau`: 162 words.
    Bau,
    /// Like `rammbock`: 149 words.
    Rammbock,
    /// Like `guß`: 148 words.
    Guß,
    /// Like `schwung`: 136 words.
    Schwung,
    /// Like `visum`: 124 words.
    Visum,
    /// Like `thema`: 123 words.
    Thema,
    /// Like `lexikon`: 121 words.
    Lexikon,
    /// Like `owrag`: 117 words.
    Owrag,
    /// Like `reichtum`: 116 words.
    Reichtum,
    /// Like `ganzes`: 111 words.
    Ganzes,
    /// Like `pyxis`: 110 words.
    Pyxis,
    /// Like `spital`: 109 words.
    Spital,
    /// Like `start`: 107 words.
    Start,
    /// Like `geschlecht`: 99 words.
    Geschlecht,
    /// Like `vogel`: 93 words.
    Vogel,
    /// Like `konto`: 89 words.
    Konto,
    /// Like `osmium`: 86 words.
    Osmium,
    /// Like `haß`: 85 words.
    Haß,
    /// Like `tagesdosis`: 84 words.
    Tagesdosis,
    /// Like `billett`: 79 words.
    Billett,
    /// Like `power`: 56 words.
    Power,
    /// Like `basis`: 53 words.
    Basis,
    /// Like `vorbau`: 53 words.
    Vorbau,
    /// Like `mythos`: 53 words.
    Mythos,
    /// Like `großmutter`: 53 words.
    Großmutter,
    /// Like `ohrloch`: 51 words.
    Ohrloch,
    /// Like `saal`: 49 words.
    Saal,
    /// Like `causa`: 48 words.
    Causa,
    /// Like `stadion`: 47 words.
    Stadion,
    /// Like `putto`: 42 words.
    Putto,
    /// Like `platt`: 40 words.
    Platt,
    /// Like `lemma`: 38 words.
    Lemma,
    /// Like `herr`: 38 words.
    Herr,
    /// Like `tochter`: 25 words.
    Tochter,
    /// Like `ablaß`: 25 words.
    Ablaß,
    /// Like `xerophyt`: 23 words.
    Xerophyt,
    /// Like `kokos`: 22 words.
    Kokos,
    /// Like `aetosaurus`: 22 words.
    Aetosaurus,
    /// Like `not`: 20 words.
    Not,
    /// Like `siemens`: 20 words.
    Siemens,
    /// Like `eiersandwich`: 20 words.
    Eiersandwich,
    /// Like `eis`: 20 words.
    Eis,
    /// Like `muß`: 19 words.
    Muß,
    /// Like `landsmann`: 19 words.
    Landsmann,
    /// Like `rindvieh`: 18 words.
    Rindvieh,
    /// Like `indiz`: 18 words.
    Indiz,
    /// Like `gravis`: 18 words.
    Gravis,
    /// Like `miss`: 16 words.
    Miss,
    /// Like `neutrum`: 16 words.
    Neutrum,
    /// Like `quinquagesima`: 15 words.
    Quinquagesima,
    /// Like `polio`: 15 words.
    Polio,
    /// Like `sinto`: 15 words.
    Sinto,
    /// Like `schloß`: 14 words.
    Schloß,
    /// Like `apex`: 14 words.
    Apex,
    /// Like `glace`: 13 words.
    Glace,
    /// Like `crash`: 13 words.
    Crash,
    /// Like `faß`: 13 words.
    Faß,
    /// Like `genitale`: 12 words.
    Genitale,
    /// Like `pharmazeutik`: 12 words.
    Pharmazeutik,
    /// Like `präsens`: 11 words.
    Präsens,
    /// Like `großbetrieb`: 11 words.
    Großbetrieb,
    /// Like `vitiligo`: 11 words.
    Vitiligo,
    /// Like `herz`: 10 words.
    Herz,
    /// Like `matrix`: 10 words.
    Matrix,
    /// Like `gondoliere`: 10 words.
    Gondoliere,
    /// Like `gravamen`: 9 words.
    Gravamen,
    /// Like `seeklima`: 9 words.
    Seeklima,
    /// Like `zagel`: 8 words.
    Zagel,
    /// Like `druckbuchstabe`: 8 words.
    Druckbuchstabe,
    /// Like `bocher`: 8 words.
    Bocher,
    /// Like `numerale`: 8 words.
    Numerale,
    /// Like `ciabatta`: 8 words.
    Ciabatta,
    /// Like `syndikus`: 8 words.
    Syndikus,
    /// Like `kleinvieh`: 8 words.
    Kleinvieh,
    /// Like `kappes`: 8 words.
    Kappes,
    /// Like `fiduz`: 8 words.
    Fiduz,
    /// Like `yeoman`: 8 words.
    Yeoman,
    /// Like `chassid`: 8 words.
    Chassid,
    /// Like `abt`: 8 words.
    Abt,
    /// Like `dressman`: 7 words.
    Dressman,
    /// Like `helix`: 7 words.
    Helix,
    /// Like `bruderherz`: 7 words.
    Bruderherz,
    /// Like `alija`: 7 words.
    Alija,
    /// Like `geschoß`: 6 words.
    Geschoß,
    /// Like `sephardi`: 6 words.
    Sephardi,
    /// Like `straß`: 6 words.
    Straß,
    /// Like `mehrzweck`: 6 words.
    Mehrzweck,
    /// Like `fluor`: 6 words.
    Fluor,
    /// Like `häs`: 6 words.
    Häs,
    /// Like `kumyß`: 6 words.
    Kumyß,
    /// Like `bütterken`: 6 words.
    Bütterken,
    /// Like `genus`: 6 words.
    Genus,
    /// Like `repräsentativsystem`: 6 words.
    Repräsentativsystem,
    /// Like `glottis`: 5 words.
    Glottis,
    /// Like `korpus`: 5 words.
    Korpus,
    /// Like `hook`: 5 words.
    Hook,
    /// Like `pharynx`: 5 words.
    Pharynx,
    /// Like `zane`: 5 words.
    Zane,
    /// Like `griwna`: 5 words.
    Griwna,
    /// Like `heros`: 5 words.
    Heros,
    /// Like `graduale`: 5 words.
    Graduale,
    /// Like `bettcouch`: 5 words.
    Bettcouch,
    /// Like `kaktus`: 5 words.
    Kaktus,
    /// Like `modus`: 4 words.
    Modus,
    /// Like `apfel`: 4 words.
    Apfel,
    /// Like `embryo`: 4 words.
    Embryo,
    /// Like `pater`: 4 words.
    Pater,
    /// Like `dinucleotid`: 4 words.
    Dinucleotid,
    /// Like `erhaltungszustand`: 4 words.
    Erhaltungszustand,
    /// Like `marend`: 4 words.
    Marend,
    /// Like `kipppunkt`: 4 words.
    Kipppunkt,
    /// Like `freie`: 4 words.
    Freie,
    /// Like `slash`: 4 words.
    Slash,
    /// Like `emissionsverb`: 4 words.
    Emissionsverb,
    /// Like `seemann`: 4 words.
    Seemann,
    /// Like `ballsaal`: 3 words.
    Ballsaal,
    /// Like `polis`: 3 words.
    Polis,
    /// Like `antioxidans`: 3 words.
    Antioxidans,
    /// Like `prinzess`: 3 words.
    Prinzess,
    /// Like `codex`: 3 words.
    Codex,
    /// Like `vigil`: 3 words.
    Vigil,
    /// Like `kursus`: 3 words.
    Kursus,
    /// Like `profoss`: 3 words.
    Profoss,
    /// Like `tory`: 3 words.
    Tory,
    /// Like `soma`: 3 words.
    Soma,
    /// Like `azymon`: 3 words.
    Azymon,
    /// Like `schängelche`: 3 words.
    Schängelche,
    /// Like `kalfaterer`: 3 words.
    Kalfaterer,
    /// Like `narrenattribut`: 3 words.
    Narrenattribut,
    /// Like `labrum`: 3 words.
    Labrum,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 170] = [
        Declension::Platte,
        Declension::Lager,
        Declension::Tag,
        Declension::Stein,
        Declension::Hündin,
        Declension::Kanon,
        Declension::Einsatz,
        Declension::Leben,
        Declension::Minderung,
        Declension::Pilot,
        Declension::Fuchs,
        Declension::Band,
        Declension::Hausgenosse,
        Declension::Action,
        Declension::Bild,
        Declension::Scham,
        Declension::Korb,
        Declension::Blauer,
        Declension::Langohr,
        Declension::Leuchtkraft,
        Declension::Loch,
        Declension::Impressum,
        Declension::Wurm,
        Declension::Kasten,
        Declension::Linke,
        Declension::Anhang,
        Declension::Kunst,
        Declension::Zerwürfnis,
        Declension::Lava,
        Declension::Ohr,
        Declension::Chauvinismus,
        Declension::Auge,
        Declension::Rom,
        Declension::Hammer,
        Declension::Klimax,
        Declension::Zirkus,
        Declension::Name,
        Declension::Zentrum,
        Declension::Boden,
        Declension::Spielmaterial,
        Declension::Bau,
        Declension::Rammbock,
        Declension::Guß,
        Declension::Schwung,
        Declension::Visum,
        Declension::Thema,
        Declension::Lexikon,
        Declension::Owrag,
        Declension::Reichtum,
        Declension::Ganzes,
        Declension::Pyxis,
        Declension::Spital,
        Declension::Start,
        Declension::Geschlecht,
        Declension::Vogel,
        Declension::Konto,
        Declension::Osmium,
        Declension::Haß,
        Declension::Tagesdosis,
        Declension::Billett,
        Declension::Power,
        Declension::Basis,
        Declension::Vorbau,
        Declension::Mythos,
        Declension::Großmutter,
        Declension::Ohrloch,
        Declension::Saal,
        Declension::Causa,
        Declension::Stadion,
        Declension::Putto,
        Declension::Platt,
        Declension::Lemma,
        Declension::Herr,
        Declension::Tochter,
        Declension::Ablaß,
        Declension::Xerophyt,
        Declension::Kokos,
        Declension::Aetosaurus,
        Declension::Not,
        Declension::Siemens,
        Declension::Eiersandwich,
        Declension::Eis,
        Declension::Muß,
        Declension::Landsmann,
        Declension::Rindvieh,
        Declension::Indiz,
        Declension::Gravis,
        Declension::Miss,
        Declension::Neutrum,
        Declension::Quinquagesima,
        Declension::Polio,
        Declension::Sinto,
        Declension::Schloß,
        Declension::Apex,
        Declension::Glace,
        Declension::Crash,
        Declension::Faß,
        Declension::Genitale,
        Declension::Pharmazeutik,
        Declension::Präsens,
        Declension::Großbetrieb,
        Declension::Vitiligo,
        Declension::Herz,
        Declension::Matrix,
        Declension::Gondoliere,
        Declension::Gravamen,
        Declension::Seeklima,
        Declension::Zagel,
        Declension::Druckbuchstabe,
        Declension::Bocher,
        Declension::Numerale,
        Declension::Ciabatta,
        Declension::Syndikus,
        Declension::Kleinvieh,
        Declension::Kappes,
        Declension::Fiduz,
        Declension::Yeoman,
        Declension::Chassid,
        Declension::Abt,
        Declension::Dressman,
        Declension::Helix,
        Declension::Bruderherz,
        Declension::Alija,
        Declension::Geschoß,
        Declension::Sephardi,
        Declension::Straß,
        Declension::Mehrzweck,
        Declension::Fluor,
        Declension::Häs,
        Declension::Kumyß,
        Declension::Bütterken,
        Declension::Genus,
        Declension::Repräsentativsystem,
        Declension::Glottis,
        Declension::Korpus,
        Declension::Hook,
        Declension::Pharynx,
        Declension::Zane,
        Declension::Griwna,
        Declension::Heros,
        Declension::Graduale,
        Declension::Bettcouch,
        Declension::Kaktus,
        Declension::Modus,
        Declension::Apfel,
        Declension::Embryo,
        Declension::Pater,
        Declension::Dinucleotid,
        Declension::Erhaltungszustand,
        Declension::Marend,
        Declension::Kipppunkt,
        Declension::Freie,
        Declension::Slash,
        Declension::Emissionsverb,
        Declension::Seemann,
        Declension::Ballsaal,
        Declension::Polis,
        Declension::Antioxidans,
        Declension::Prinzess,
        Declension::Codex,
        Declension::Vigil,
        Declension::Kursus,
        Declension::Profoss,
        Declension::Tory,
        Declension::Soma,
        Declension::Azymon,
        Declension::Schängelche,
        Declension::Kalfaterer,
        Declension::Narrenattribut,
        Declension::Labrum,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 170] = [
    // Platte: 45,633 words (uhr, schadenfreude, pr, w, bestellung, kugelschnecke).
    declension!("platte", 45633, "~", [gender: Feminine];
    stem sg: "~- like platte";
    stem pl: "~n- like platte";
    gen_: _, derived;
    dat: derived, _;
    acc: derived, derived;
    ),
    // Lager: 21,992 words (september, november, dezember, taiwaner, possessivpronomen, papierflieger). Like Platte, except in 3 cells: nom pl, dat sg, acc sg.
    declension!("lager", 21992, "~", like Platte;
    stem sg: "~- like lager";
    nom: _, "~";
    dat: derived, _;
    acc: derived, _;
    ),
    // Tag: 16,583 words (samstag, parlament, fisch, schaf, nilpferd, flusspferd). Like Platte, except in 3 cells: gen pl, acc sg, acc pl.
    declension!("tag", 16583, "~", like Platte;
    stem sg: "~- like tag";
    stem pl: "~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Stein: 8,588 words (german, muslim, sonnabend, honig, milan, schicksal). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("stein", 8588, "~", like Lager;
    stem pl: "~e- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Hündin: 7,329 words (ärztin, freundin, ehegattin, gattin, gemahlin, sekretärin). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("hündin", 7329, "~", [gender: Feminine], like Platte;
    stem pl: "~nen- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Kanon: 5,939 words (ram, am, ufo, mg, pb, moslem). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("kanon", 5939, "~", like Lager;
    stem pl: "~s- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Einsatz: 4,974 words (schneeball, zahn, zahnarzt, raum, schatz, zusammenklang).
    declension!("einsatz", 4974, "~a~", [gender: Masculine];
    stem sg: "~a~- like tag";
    stem pl: "~ä~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Leben: 4,155 words (wermut, eskimo, ampere, anime, axolotl, blau). Like Lager, except in 1 cell: dat pl.
    declension!("leben", 4155, "~", [gender: Neuter], like Lager;
    dat: _, "~";
    ),
    // Minderung: 3,987 words (eu, wv, vl, as-dur, h-dur, putzfrau). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("minderung", 3987, "~", like Platte;
    stem pl: "~en- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Pilot: 2,178 words (christ, präsident, narr, magyar, buddhist, gigant). Like Minderung.
    declension!("pilot", 2178, "~", [gender: Masculine], like Minderung;
    stem sg: "~- like pilot";
    ),
    // Fuchs: 2,004 words (ehebruch, fuchs, zug, aufzug, turm, fuß).
    declension!("fuchs", 2004, "~u~", [gender: Masculine];
    stem sg: "~u~- like tag";
    stem pl: "~ü~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Band: 1,797 words (haus, schiebedach, kraut, glücksrad, wald, blatt). Like Einsatz, except in 2 cells: gen pl, acc pl.
    declension!("band", 1797, "~a~", like Einsatz;
    stem pl: "~ä~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Hausgenosse: 1,323 words (japanese, chinese, vietnamese, nepalese, togolese, hesse). Like Platte, except in 3 cells: gen sg, dat sg, acc sg.
    declension!("hausgenosse", 1323, "~", [gender: Masculine], like Platte;
    gen_: "~n", _;
    dat: "~n", _;
    acc: "~n", _;
    ),
    // Action: 1,310 words (led, dvd, aborigine, prosecco, jodhpur, armut). Like Kanon, except in 1 cell: gen sg.
    declension!("action", 1310, "~", like Kanon;
    gen_: "~", _;
    ),
    // Bild: 1,195 words (zeitgeist, geist, licht, schwert, bild, brett). Like Tag, except in 2 cells: gen pl, acc pl.
    declension!("bild", 1195, "~", like Tag;
    stem pl: "~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Scham: 1,151 words (a, f, y, o, aids, x). Like Leben, except in 1 cell: gen sg.
    declension!("scham", 1151, "~", like Leben;
    gen_: "~", _;
    ),
    // Korb: 1,014 words (warenkorb, kopf, dummkopf, block, bock, borg).
    declension!("korb", 1014, "~o~", [gender: Masculine];
    stem sg: "~o~- like tag";
    stem pl: "~ö~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Blauer: 991 words (homosexueller, deutscher, windischer, süßer, federweißer, lieber). Like Hausgenosse, except in 4 cells: nom sg, nom pl, gen pl, dat sg.
    declension!("blauer", 991, "~r", [gender: Masculine], like Hausgenosse;
    nom: "~r", "~";
    gen_: _, "~r";
    dat: "~m", _;
    ),
    // Langohr: 971 words (administrator, aggressor, agitator, alligator, asthma, autor). Like Stein, except in 1 cell: nom pl.
    declension!("langohr", 971, "~", like Stein;
    nom: _, "~en";
    ),
    // Leuchtkraft: 910 words (maus, stadt, nacht, sau, panzerfaust, bank). Like Quinquagesima with `~` after each pattern (`~e` after ä), except in 1 cell: dat pl.
    declension!("leuchtkraft", 910, "~a~", [gender: Feminine], like Quinquagesima with "~", "~e" after "ä";
    dat: _, "~ä~en";
    ),
    // Loch: 605 words (vorhängeschloss, zorn, horn, loch, wort, herrenvolk). Like Korb, except in 2 cells: gen pl, acc pl.
    declension!("loch", 605, "~o~", like Korb;
    stem pl: "~ö~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Impressum: 581 words (impressum, elysium, americium, aquarium, atrium, auditorium). Like Stein with `ˇ` after each pattern (`nˇ` after e).
    declension!("impressum", 581, "~ˇ", [gender: Neuter], like Stein with "ˇ", "nˇ" after "e";
    ),
    // Wurm: 565 words (buch, übersetzungswörterbuch, wörterbuch, wurm, gut, knoblauch). Like Fuchs, except in 2 cells: gen pl, acc pl.
    declension!("wurm", 565, "~u~", like Fuchs;
    stem pl: "~ü~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Kasten: 517 words (garten, baden, laden, kindergarten, schaden, flughafen). Like Leuchtkraft, except in 4 cells: gen pl, dat sg, acc sg, acc pl.
    declension!("kasten", 517, "~a~", like Leuchtkraft;
    stem sg: "~a~- like lager";
    stem pl: "~ä~- like platte";
    gen_: _, derived;
    dat: derived, _;
    acc: derived, derived;
    ),
    // Linke: 505 words (arme, deutsche, homosexuelle, variable, obdachlose, alte). Like Lager, except in 3 cells: gen sg, gen pl, dat sg.
    declension!("linke", 505, "~", [gender: Feminine], like Lager;
    gen_: "~r", "~r";
    dat: "~r", _;
    ),
    // Anhang: 452 words (gaul, zugzwang, geschäftsablauf, waffenstillstand, eckzahn, stuhlgang). Like Quinquagesima with `~` after each pattern (`~e` after ä), except in 2 cells: gen sg, dat pl.
    declension!("anhang", 452, "~a~", [gender: Masculine], like Quinquagesima with "~", "~e" after "ä";
    gen_: "~a~s", _;
    dat: _, "~ä~en";
    ),
    // Kunst: 442 words (kuh, sehnsucht, frucht, erdnuss, bratwurst, luft). Like Platte with `u~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("kunst", 442, "~u~", [gender: Feminine], like Platte with "u~";
    nom: _, "~ü~e";
    dat: _, "~ü~en";
    ),
    // Zerwürfnis: 439 words (verhältnis, as, autobus, omnibus, bus, bambus). Like Platte, except in 4 cells: gen sg, gen pl, dat sg, acc pl.
    declension!("zerwürfnis", 439, "~", like Platte;
    stem pl: "~se- like lager";
    gen_: "~ses", derived;
    dat: "~|~se", _;
    acc: _, derived;
    ),
    // Lava: 419 words (lyssa, tara, agenda, algebra, ambrosia, aura). Like Minderung with `` after each pattern (`a` after ~).
    declension!("lava", 419, "~a", [gender: Feminine], like Minderung with "", "a" after "~";
    ),
    // Ohr: 411 words (weltschmerz, schmerz, aug, ohr, gör, insekt). Like Tag, except in 1 cell: nom pl.
    declension!("ohr", 411, "~", like Tag;
    nom: _, "~en";
    ),
    // Chauvinismus: 385 words (kapitalismus, analphabetismus, chiasmus, virus, marxismus, kommunismus). Like Minderung with `` after each pattern (`us` after ~).
    declension!("chauvinismus", 385, "~us", [gender: Masculine], like Minderung with "", "us" after "~";
    ),
    // Auge: 374 words (auge, jade, jul, karaoke, satyr, see). Like Platte, except in 2 cells: dat sg, acc sg.
    declension!("auge", 374, "~", like Platte;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Rom: 361 words (rom, vakuum, laudanum, maximum, minimum, optimum). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("rom", 361, "~", [gender: Neuter], like Lager;
    stem pl: "~a- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Hammer: 314 words (vater, hammer, nagel, erdapfel, handel, schnabel). Like Quinquagesima with `~` after each pattern (`~n` after ä), except in 2 cells: nom pl, gen sg.
    declension!("hammer", 314, "~a~", like Quinquagesima with "~", "~n" after "ä";
    nom: _, "~ä~";
    gen_: "~a~s", _;
    ),
    // Klimax: 214 words (april, märz, august, gross, mars, nichts). Like Stein, except in 1 cell: gen sg.
    declension!("klimax", 214, "~", like Stein;
    gen_: "~", _;
    ),
    // Zirkus: 210 words (exodus, mercedes, abakus, albatros, bonus, circus). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("zirkus", 210, "~", like Platte;
    stem pl: "~se- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Name: 205 words (eigenname, familienname, name, kurzname, buchstabe, funke). Like Hausgenosse, except in 1 cell: gen sg.
    declension!("name", 205, "~", [gender: Masculine], like Hausgenosse;
    gen_: "~ns", _;
    ),
    // Zentrum: 193 words (actinium, album, aluminium, bohrium, cadmium, californium). Like Minderung with `` after each pattern (`um` after ~), except in 1 cell: gen sg.
    declension!("zentrum", 193, "~um", like Minderung with "", "um" after "~";
    gen_: "~ums", _;
    ),
    // Boden: 179 words (boden, fußboden, bogen, backofen, teppichboden, dachboden). Like Korb, except in 4 cells: gen pl, dat sg, acc sg, acc pl.
    declension!("boden", 179, "~o~", [gender: Masculine], like Korb;
    stem sg: "~o~- like lager";
    stem pl: "~ö~- like platte";
    gen_: _, derived;
    dat: derived, _;
    acc: derived, derived;
    ),
    // Spielmaterial: 174 words (material, partizip, filmmaterial, reptil, myzel, kapital). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("spielmaterial", 174, "~", like Lager;
    stem pl: "~ien- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Bau: 162 words (bau, aufbau, ackerbau, ozonabbau, automobilbau, flugzeugbau). Like Platte, except in 3 cells: gen sg, gen pl, acc pl.
    declension!("bau", 162, "~", [gender: Masculine], like Platte;
    stem pl: "~ten- like platte";
    gen_: "~es|~s", derived;
    acc: _, derived;
    ),
    // Rammbock: 149 words (tenor, bahnhof, erzbischof, herzog, koch, floh). Like Korb, except in 2 cells: dat sg, acc sg.
    declension!("rammbock", 149, "~o~", like Korb;
    stem sg: "~o~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Guß: 148 words (kuß, schluß, guß, fluß, genuß, abfluß).
    declension!("guß", 148, "~uß", [gender: Masculine];
    stem sg: "~u- like guß";
    stem pl: "~üsse- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Schwung: 136 words (schwung, seehund, fahrstuhl, einspruch, leuchtturm, sonderzug). Like Kunst, except in 2 cells: dat sg, acc sg.
    declension!("schwung", 136, "~u~", [gender: Masculine], like Kunst;
    stem sg: "~u~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Visum: 124 words (einfallsreichtum, konsum, neolithikum, gottesgnadentum, knochenwachstum, schiitentum). Like Rom with `` after each pattern (`um` after ~), except in 1 cell: gen sg.
    declension!("visum", 124, "~um", like Rom with "", "um" after "~";
    gen_: "~ums", _;
    ),
    // Thema: 123 words (aroma, charisma, diorama, dogma, drama, magma). Like Minderung with `` after each pattern (`a` after ~), except in 1 cell: gen sg.
    declension!("thema", 123, "~a", [gender: Neuter], like Minderung with "", "a" after "~";
    gen_: "~as", _;
    ),
    // Lexikon: 121 words (lexikon, macron, mitochondrion, oxymoron, xenon, periastron). Like Rom with `` after each pattern (`on` after ~), except in 1 cell: gen sg.
    declension!("lexikon", 121, "~on", [gender: Neuter], like Rom with "", "on" after "~";
    gen_: "~ons", _;
    ),
    // Owrag: 117 words (anus, hippocampus, incubus, phallus, radius, stimulus). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("owrag", 117, "~", [gender: Masculine], like Platte;
    stem pl: "~i- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Reichtum: 116 words (coulomb, bruder, gefahrgut, reichtum, stiefbruder, priapswurm). Like Wurm, except in 2 cells: dat sg, acc sg.
    declension!("reichtum", 116, "~u~", like Wurm;
    stem sg: "~u~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Ganzes: 111 words (adlerjunges, schwanenjunges, junges, neugeborenes, vielfaches, immaterielles). Like Blauer, except in 2 cells: nom sg, acc sg.
    declension!("ganzes", 111, "~s", [gender: Neuter], like Blauer;
    nom: "~s", _;
    acc: derived, _;
    ),
    // Pyxis: 110 words (epiglottis, pyxis, apsis, tonsillitis, appendizitis, sinusitis). Like Platte with `s` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("pyxis", 110, "~s", [gender: Feminine], like Platte with "s";
    nom: _, "~den";
    dat: _, "~den";
    ),
    // Spital: 109 words (fahrrad, sauerkraut, geschmack, schwimmbad, unkraut, goalmann). Like Quinquagesima with `~` after each pattern (`~er` after ä), except in 2 cells: gen sg, dat pl.
    declension!("spital", 109, "~a~", like Quinquagesima with "~", "~er" after "ä";
    gen_: "~a~s", _;
    dat: _, "~ä~ern";
    ),
    // Start: 107 words (start, blankett, projektstart, sprachtest, kartoffelomelett, eignungstest). Like Bau, except in 3 cells: nom pl, gen pl, dat pl.
    declension!("start", 107, "~", like Bau;
    nom: _, "~s|~e";
    gen_: _, "~e|~s";
    dat: _, "~s|~en";
    ),
    // Geschlecht: 99 words (regiment, ski, geschlecht, schalenwild, schild, abblendlicht). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("geschlecht", 99, "~", like Lager;
    stem pl: "~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Vogel: 93 words (vogel, watvogel, greifvogel, kloster, kanarienvogel, eisvogel). Like Boden, except in 2 cells: gen pl, acc pl.
    declension!("vogel", 93, "~o~", like Boden;
    stem pl: "~ö~- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Konto: 89 words (risiko, konto, szenario, saldo, fresko, benutzerkonto). Like Minderung with `` after each pattern (`o` after ~), except in 1 cell: gen sg.
    declension!("konto", 89, "~o", like Minderung with "", "o" after "~";
    gen_: "~os", _;
    ),
    // Osmium: 86 words (darmstadtium, dubnium, einsteinium, fermium, gadolinium, germanium). Like Lager with `ˇ` after each pattern.
    declension!("osmium", 86, "~ˇ", [gender: Neuter], like Lager with "ˇ";
    ),
    // Haß: 85 words (haß, abszeß, bräunungsprozeß, judenhaß, geschoß, prozeß). Like Zerwürfnis with `ˇ` after each pattern.
    declension!("haß", 85, "~ˇ", like Zerwürfnis with "ˇ";
    ),
    // Tagesdosis: 84 words (analysis, atlas, skepsis, katharsis, gnosis, tagesdosis). Like Minderung with `ˇ` after each pattern.
    declension!("tagesdosis", 84, "~ˇ", [gender: Feminine], like Minderung with "ˇ";
    ),
    // Billett: 79 words (billet, deck, toast, wohl, hungerstreik, börsencrash). Like Tag, except in 2 cells: gen pl, acc pl.
    declension!("billett", 79, "~", like Tag;
    stem pl: "~s- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Power: 56 words (e, ave, michel, nässe, randale, power). Like Platte, except in 1 cell: nom pl.
    declension!("power", 56, "~", like Platte;
    nom: _, "~";
    ),
    // Basis: 53 words (amaryllis, basis, galaxis, genesis, praxis, synopsis). Like Minderung with `` after each pattern (`is` after ~).
    declension!("basis", 53, "~is", like Minderung with "", "is" after "~";
    ),
    // Vorbau: 53 words (mastodon, altbau, vorbau, landbau, maschinenbau, kupferbergbau). Like Bau, except in 2 cells: dat sg, acc sg.
    declension!("vorbau", 53, "~", like Bau;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Mythos: 53 words (chaos, mythos, kosmos, epos, amphiprostylos, pathos). Like Minderung with `` after each pattern (`os` after ~).
    declension!("mythos", 53, "~os", like Minderung with "", "os" after "~";
    ),
    // Großmutter: 53 words (puffmutter, mutter, großmutter, schwiegermutter, urgroßmutter, stiefmutter). Like Platte with `u~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("großmutter", 53, "~u~", [gender: Feminine], like Platte with "u~";
    nom: _, "~ü~";
    dat: _, "~ü~n";
    ),
    // Ohrloch: 51 words (sommerloch, nebelhorn, herrgott, fachwort, affenarschloch, gebirgsdorf). Like Loch, except in 2 cells: dat sg, acc sg.
    declension!("ohrloch", 51, "~o~", like Loch;
    stem sg: "~o~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Saal: 49 words (saal, prunksaal, operationssaal, hörsaal, wartesaal, kursaal). Like Einsatz, except in 1 cell: acc sg.
    declension!("saal", 49, "~aa~", [gender: Masculine], like Einsatz;
    stem sg: "~aa~- like tag";
    acc: derived, _;
    ),
    // Causa: 48 words (amygdala, retina, supernova, interferon-gamma, causa, rosazea). Like Klimax, except in 1 cell: dat pl.
    declension!("causa", 48, "~", like Klimax;
    dat: _, "~e";
    ),
    // Stadion: 47 words (ganglion, skioptikon, stadion, olympiastadion, idiotikon, distichon). Like Causa with `~` after each pattern (`o~` after ~), except in 1 cell: gen sg.
    declension!("stadion", 47, "~o~", [gender: Neuter], like Causa with "~", "o~" after "~";
    gen_: "~o~s", _;
    ),
    // Putto: 42 words (tempo, mafioso, limoncello, paparazzo, scherzo, peperoncino). Like Owrag with `` after each pattern (`o` after ~), except in 1 cell: gen sg.
    declension!("putto", 42, "~o", like Owrag with "", "o" after "~";
    gen_: "~os", _;
    ),
    // Platt: 40 words (werkstatt, autoreparaturwerkstatt, statt, platt, zinngießerwerkstatt, walstatt). Like Quinquagesima with `~` after each pattern (`~en` after ä).
    declension!("platt", 40, "~a~", [gender: Feminine], like Quinquagesima with "~", "~en" after "ä";
    ),
    // Lemma: 38 words (schema, trauma, klima, lemma, weltklima, analemma). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("lemma", 38, "~", [gender: Neuter], like Lager;
    stem pl: "~ta- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Herr: 38 words (herr, lehnsherr, kriegsherr, feldherr, freiherr, schirmherr). Like Minderung, except in 3 cells: gen sg, dat sg, acc sg.
    declension!("herr", 38, "~", [gender: Masculine], like Minderung;
    gen_: "~n|~en", _;
    dat: "~n|~en", _;
    acc: "~n|~en", _;
    ),
    // Tochter: 25 words (tochter, schwiegertochter, stieftochter, königstochter, ziehtochter, bauerntochter). Like Platte with `o~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("tochter", 25, "~o~", [gender: Feminine], like Platte with "o~";
    nom: _, "~ö~";
    dat: _, "~ö~n";
    ),
    // Ablaß: 25 words (naß, ablaß, paß, anlaß, nachlaß, kwaß). Like Platte, except in 4 cells: nom sg, gen sg, gen pl, acc pl.
    declension!("ablaß", 25, "~aß", [gender: Masculine], like Platte;
    stem pl: "~ässe- like lager";
    nom: "~aß", _;
    gen_: "~asses", derived;
    acc: _, derived;
    ),
    // Xerophyt: 23 words (karrierist, minorist, xerophyt, sporophyt, gametophyt, lithophyt). Like Minderung, except in 1 cell: gen sg.
    declension!("xerophyt", 23, "~", [gender: Masculine], like Minderung;
    gen_: "~en", _;
    ),
    // Kokos: 22 words (prostylos, topos, kokos, uroboros, aulos, kantharos). Like Owrag with `` after each pattern (`s` after ~).
    declension!("kokos", 22, "~s", like Owrag with "", "s" after "~";
    ),
    // Aetosaurus: 22 words (dinosaurus, arizonasaurus, allosaurus, apatosaurus, brachiosaurus, stegosaurus). Like Owrag with `us` after each pattern (`er` after i), except in 1 cell: dat pl.
    declension!("aetosaurus", 22, "~us", [gender: Masculine], like Owrag with "us", "er" after "i";
    dat: _, "~iern";
    ),
    // Not: 20 words (not, hungersnot, atemnot, seenot, zeitnot, noth). Like Platte with `o~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("not", 20, "~o~", like Platte with "o~";
    nom: _, "~ö~e";
    dat: _, "~ö~en";
    ),
    // Siemens: 20 words (siemens, stimulans, gottseibeiuns, ingrediens, formans, adjuvans). Like Platte with `s` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("siemens", 20, "~s", like Platte with "s";
    nom: _, "~zien";
    dat: _, "~zien";
    ),
    // Eiersandwich: 20 words (putensandwich, schinkensandwich, salamisandwich, wurstsandwich, steaksandwich, erdnussbuttersandwich). Like Platte, except in 4 cells: nom pl, gen sg, gen pl, dat pl.
    declension!("eiersandwich", 20, "~", [gender: Neuter], like Platte;
    nom: _, "~s|~es|~e";
    gen_: "~es|~|~s", "~es|~e|~s";
    dat: _, "~s|~es|~en";
    ),
    // Eis: 20 words (eis, nein, fruchteis, packeis, kirsch, toteis). Like Leben, except in 1 cell: acc sg.
    declension!("eis", 20, "~", like Leben;
    stem sg: "~- like eis";
    acc: derived, _;
    ),
    // Muß: 19 words (erdnuß, muskatnuß, nuß, haselnuß, waschnuß, muß). Like Platte with `uß` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("muß", 19, "~uß", like Platte with "uß";
    nom: _, "~üsse";
    dat: _, "~üssen";
    ),
    // Landsmann: 19 words (landsmann, feuerwehrmann, geschäftsmann, hauptmann, landeshauptmann, vertrauensmann).
    declension!("landsmann", 19, "~mann", [gender: Masculine];
    stem sg: "~mann- like tag";
    stem pl: "~- like landsmann";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Rindvieh: 18 words (vieh, milchvieh, rindvieh, mastvieh, nutzvieh, krabbelvieh). Like Leuchtkraft, except in 4 cells: nom sg, gen sg, gen pl, acc pl.
    declension!("rindvieh", 18, "~~", [gender: Neuter], like Leuchtkraft;
    stem pl: "~c~er- like lager";
    nom: "~~", _;
    gen_: "~~es", derived;
    acc: _, derived;
    ),
    // Indiz: 18 words (mineral, adverb, fossil, indiz, privileg, gründungsprivileg). Like Tag, except in 2 cells: gen pl, acc pl.
    declension!("indiz", 18, "~", [gender: Neuter], like Tag;
    stem pl: "~ien- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Gravis: 18 words (gravis, tenuis, myiasis, acidosis, classis, amanuensis). Like Causa with `i~` after each pattern (`~` after e).
    declension!("gravis", 18, "~i~", like Causa with "i~", "~" after "e";
    ),
    // Miss: 16 words (kautsch, ranch, smartwatch, inbox, bugfix, bitch). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("miss", 16, "~", like Platte;
    stem pl: "~es- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Neutrum: 16 words (neutrum, visum, publikum, antibiotikum, durchreisevisum, kuriosum). Like Rom with `ˇ` after each pattern.
    declension!("neutrum", 16, "~ˇ", [gender: Neuter], like Rom with "ˇ";
    ),
    // Quinquagesima: 15 words (quinquagesima, präantepänultima, liquida, muta, pänultima, antepänultima). Like Platte with `a` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("quinquagesima", 15, "~a", [gender: Feminine], like Platte with "a";
    nom: _, "~ä";
    dat: _, "~ä";
    ),
    // Polio: 15 words (fellatio, ratio, autofellatio, polio, defensio, subdivisio). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("polio", 15, "~", like Platte;
    stem pl: "~nes- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Sinto: 15 words (sinto, antipasto, guerrigliero, kyudo, tifoso, fianchetto). Like Owrag with `` after each pattern (`o` after ~).
    declension!("sinto", 15, "~o", like Owrag with "", "o" after "~";
    ),
    // Schloß: 14 words (schloß, vorhängeschloß, barockschloß, königsschloß, luftschloß, zahlenschloß).
    declension!("schloß", 14, "~oß", [gender: Neuter];
    stem sg: "~o- like guß";
    stem pl: "~össer- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Apex: 14 words (index, hitzeindex, apex, kodex, verbraucherpreisindex, synthese-index). Like Owrag with `z~s` after each pattern (`~x` after ~).
    declension!("apex", 14, "~~x", [gender: Masculine], like Owrag with "z~s", "~x" after "~";
    ),
    // Glace: 13 words (kabyle, glace, peschmerge, straßenjunge, normanne, paröke). Like Platte, except in 1 cell: gen sg.
    declension!("glace", 13, "~", like Platte;
    gen_: "~n", _;
    ),
    // Crash: 13 words (lunch, cash, match, coach, crash, lachflash). Like Eis, except in 2 cells: gen pl, acc pl.
    declension!("crash", 13, "~", like Eis;
    stem pl: "~es- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Faß: 13 words (faß, weinfaß, pulverfaß, tintenfaß, wasserfaß, holzfaß). Like Ablaß, except in 3 cells: gen pl, acc sg, acc pl.
    declension!("faß", 13, "~aß", [gender: Neuter], like Ablaß;
    stem sg: "~a- like guß";
    stem pl: "~ässer- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Genitale: 12 words (generale, korporale, genitale, dimissoriale, adverbiale, insigne). Like Owrag with `~n` after each pattern (`~` after ~), except in 1 cell: gen sg.
    declension!("genitale", 12, "~~", [gender: Neuter], like Owrag with "~n", "~" after "~";
    gen_: "~~s", _;
    ),
    // Pharmazeutik: 12 words (kosmetik, pharmazeutik, trichobothrium, ostium, subphylum, kislew). Like Rom, except in 1 cell: gen sg.
    declension!("pharmazeutik", 12, "~", like Rom;
    gen_: "~", _;
    ),
    // Präsens: 11 words (präsens, deponens, definiens, präteritopräsens, präterito-präsens, rubefaziens). Like Platte with `s` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("präsens", 11, "~s", [gender: Neuter], like Platte with "s";
    nom: _, "~tia";
    dat: _, "~tia";
    ),
    // Großbetrieb: 11 words (portfolioumschlag, finanzierungsvorgang, anlagehorizont, anlageparameter, anlagezeitraum, portfolioumsatz). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("großbetrieb", 11, "~", [gender: Masculine], like Lager;
    stem pl: "~-e- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Vitiligo: 11 words (vitiligo, vertigo, kendo, subordo, infraordo, goshindo). Like Owrag with `nes` after each pattern (`o` after ~).
    declension!("vitiligo", 11, "~o", like Owrag with "nes", "o" after "~";
    ),
    // Herz: 10 words (herz, schwesterherz, sportlerherz, sportherz, athletenherz, spenderherz). Like Minderung, except in 2 cells: gen sg, dat sg.
    declension!("herz", 10, "~", [gender: Neuter], like Minderung;
    gen_: "~ens", _;
    dat: "~en", _;
    ),
    // Matrix: 10 words (matrix, varix, bellatrix, diagonalmatrix, fallmatrix, brandfallmatrix). Like Platte with `x` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("matrix", 10, "~x", [gender: Feminine], like Platte with "x";
    nom: _, "~zen";
    dat: _, "~zen";
    ),
    // Gondoliere: 10 words (gondoliere, monsignore, panettone, minestrone, visconte, bersagliere). Like Owrag with `` after each pattern (`e` after ~).
    declension!("gondoliere", 10, "~e", like Owrag with "", "e" after "~";
    ),
    // Gravamen: 9 words (wasservolumen, wurzelnomen, notexamen, gravamen, lungenvolumen, juraexamen). Like Owrag with `~a` after each pattern (`e~` after ~), except in 1 cell: gen sg.
    declension!("gravamen", 9, "~e~", [gender: Neuter], like Owrag with "~a", "e~" after "~";
    gen_: "~e~s", _;
    ),
    // Seeklima: 9 words (tropenklima, rebenklima, eisklima, trockenklima, kontinentalklima, seeklima). Like Vorbau, except in 1 cell: nom pl.
    declension!("seeklima", 9, "~", [gender: Neuter], like Vorbau;
    nom: _, "~te";
    ),
    // Zagel: 8 words (gegacker, zagel, gemecker, quargel, röhrenfernseher, anzettel). Like Lager, except in 1 cell: acc sg.
    declension!("zagel", 8, "~", like Lager;
    stem sg: "~- like tag";
    acc: derived, _;
    ),
    // Druckbuchstabe: 8 words (kleinbuchstabe, haufe, druckbuchstabe, großdruckbuchstabe, kursivbuchstabe, doppelbuchstabe). Like Platte, except in 1 cell: gen sg.
    declension!("druckbuchstabe", 8, "~", [gender: Masculine], like Platte;
    gen_: "~ns|~n", _;
    ),
    // Bocher: 8 words (zaddik, cherub, bocher, pilaw, moschaw, kerub). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("bocher", 8, "~", like Lager;
    stem pl: "~im- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Numerale: 8 words (kardinale, ordinale, numerale, pronominale, antifebrile, quale). Like Owrag with `a` after each pattern (`e` after ~), except in 1 cell: gen sg.
    declension!("numerale", 8, "~e", [gender: Neuter], like Owrag with "a", "e" after "~";
    gen_: "~es", _;
    ),
    // Ciabatta: 8 words (pulcinella, stracciatella, ciabatta, aranciata, viscontessa, pannacotta). Like Causa with `` after each pattern (`a` after ~).
    declension!("ciabatta", 8, "~a", like Causa with "", "a" after "~";
    ),
    // Syndikus: 8 words (syndikus, kretikus, prokeleusmatikus, spondiakus, askus, medikus). Like Platte with `kus` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("syndikus", 8, "~kus", [gender: Masculine], like Platte with "kus";
    nom: _, "~zi";
    dat: _, "~zi";
    ),
    // Kleinvieh: 8 words (stimmvieh, kleinvieh, urvieh, merzvieh, drecksvieh, katzenvieh). Like Rindvieh, except in 2 cells: dat sg, acc sg.
    declension!("kleinvieh", 8, "~~", [gender: Neuter], like Rindvieh;
    stem sg: "~~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Kappes: 8 words (kappes, fuppes, nippes, varietas, gens, regens). Like Platte with `~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("kappes", 8, "~~", like Platte with "~";
    nom: _, "~te~";
    dat: _, "~te~";
    ),
    // Fiduz: 8 words (pferdefuhrwerk, fiduz, baustil, kornkreis, garbenbund, pferdewirt). Like Tag, except in 1 cell: dat sg.
    declension!("fiduz", 8, "~", like Tag;
    dat: "~e", _;
    ),
    // Yeoman: 8 words (stuntman, atman, yeoman, selfmademan, heman, mediaman). Like Causa with `a~` after each pattern (`~` after e).
    declension!("yeoman", 8, "~a~", like Causa with "a~", "~" after "e";
    ),
    // Chassid: 8 words (kibbuz, kubbuz, chassid, sofer, soferet, gennesaret). Like Bocher, except in 1 cell: gen sg.
    declension!("chassid", 8, "~", like Bocher;
    gen_: "~", _;
    ),
    // Abt: 8 words (arzt, abt, angst, arsch, axt, ast).
    declension!("abt", 8, "a~";
    nom: "a~", "ä~e";
    gen_: "a~es|a~s", _;
    dat: "a~|a~e", "ä~en";
    ),
    // Dressman: 7 words (anchorman, gentleman, dressman, ironman, dutchman, gunman). Like Causa with `~` after each pattern (`a~` after ~), except in 1 cell: gen sg.
    declension!("dressman", 7, "~a~", [gender: Masculine], like Causa with "~", "a~" after "~";
    gen_: "~a~s", _;
    ),
    // Helix: 7 words (helix, vox, unix, volvox, obstetrix, dux). Like Platte with `x` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("helix", 7, "~x", like Platte with "x";
    nom: _, "~ces";
    dat: _, "~ces";
    ),
    // Bruderherz: 7 words (artischockenherz, bruderherz, menschenherz, frauenherz, pferdeherz, scheißherz). Like Minderung, except in 1 cell: gen sg.
    declension!("bruderherz", 7, "~", [gender: Neuter], like Minderung;
    gen_: "~ens|~es", _;
    ),
    // Alija: 7 words (aliya, alija, chanukkia, mesusa, semicha, scheicha). Like Platte with `a` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("alija", 7, "~a", [gender: Feminine], like Platte with "a";
    nom: _, "~ot";
    dat: _, "~ot";
    ),
    // Geschoß: 6 words (biß, schiß, riß, imbiß, beschiß, bluterguß).
    declension!("geschoß", 6, "~ß", [gender: Masculine];
    stem sg: "~- like guß";
    stem pl: "~sse- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Sephardi: 6 words (sephardi, energieaufnahme, aschkenasi, charedi, mizrachi, misrachi). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("sephardi", 6, "~", like Platte;
    stem pl: "~m- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Straß: 6 words (verdammniß, verdamniß, straß, profeß, erkenntniß, kenntniß). Like Action with `ß` after each pattern (`se` after s), except in 1 cell: dat pl.
    declension!("straß", 6, "~ß", like Action with "ß", "se" after "s";
    dat: _, "~ssen";
    ),
    // Mehrzweck: 6 words (verdachtsmoment, häufungspunkt, mehrzweck, nierenfett, erkrankungsbeginn, tragegefühl). Like Tag, except in 1 cell: dat pl.
    declension!("mehrzweck", 6, "~", like Tag;
    dat: _, "~e";
    ),
    // Fluor: 6 words (fluor, tremor, liquor, real, odor, pikador). Like Miss, except in 2 cells: dat sg, acc sg.
    declension!("fluor", 6, "~", like Miss;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Häs: 6 words (os, versailles, häß, lälles, häs, narrenhäs). Like Platte, except in 3 cells: nom pl, gen sg, dat pl.
    declension!("häs", 6, "~", like Platte;
    nom: _, "~er|~";
    gen_: "~|~es", _;
    dat: _, "~ern|~";
    ),
    // Kumyß: 6 words (prinzeß, bekandtnuß, kumyß, stewardeß, beisaß, kothsaß). Like Action with `sen` after each pattern (`ß` after ~).
    declension!("kumyß", 6, "~ß", like Action with "sen", "ß" after "~";
    ),
    // Bütterken: 6 words (werken, bütterken, döneken, pädken, fietsken, dönneken). Like Glace with `n` after each pattern (`s` after n), except in 2 cells: nom pl, dat pl.
    declension!("bütterken", 6, "~n", [gender: Neuter], like Glace with "n", "s" after "n";
    nom: _, "~s|~ns|~n";
    dat: _, "~s|~ns|~n";
    ),
    // Genus: 6 words (venus, genus, opus, onus, subgenus, realgenus). Like Causa with `ra` after each pattern (`us` after ~).
    declension!("genus", 6, "~us", like Causa with "ra", "us" after "~";
    ),
    // Repräsentativsystem: 6 words (natron, ätznatron, dynatron, bürgerheer, laurisilva, repräsentativsystem). Like Stein, except in 1 cell: dat pl.
    declension!("repräsentativsystem", 6, "~", like Stein;
    dat: _, "~e";
    ),
    // Glottis: 5 words (glottis, klitoris, glans, capsulitis, conjunctivitis). Like Platte with `~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("glottis", 5, "~~", [gender: Feminine], like Platte with "~";
    nom: _, "~de~";
    dat: _, "~de~";
    ),
    // Korpus: 5 words (tempus, korpus, sprachkorpus, corpus, textkorpus). Like Platte with `us` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("korpus", 5, "~us", [gender: Neuter], like Platte with "us";
    nom: _, "~ora";
    dat: _, "~ora";
    ),
    // Hook: 5 words (koog, hook, schooß, schoos, schooss). Like Korb, except in 1 cell: acc sg.
    declension!("hook", 5, "~oo~", [gender: Masculine], like Korb;
    stem sg: "~oo~- like eis";
    acc: derived, _;
    ),
    // Pharynx: 5 words (pharynx, quinkunx, larynx, phorminx, salpinx). Like Platte with `x` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("pharynx", 5, "~x", like Platte with "x";
    nom: _, "~gen";
    dat: _, "~gen";
    ),
    // Zane: 5 words (condottiere, kondottiere, bacile, zanne, zane). Like Owrag with `` after each pattern (`e` after ~), except in 1 cell: gen sg.
    declension!("zane", 5, "~e", like Owrag with "", "e" after "~";
    gen_: "~es", _;
    ),
    // Griwna: 5 words (isba, stotinka, papirossa, naliwka, griwna). Like Owrag with `` after each pattern (`a` after ~).
    declension!("griwna", 5, "~a", [gender: Feminine], like Owrag with "", "a" after "~";
    ),
    // Heros: 5 words (heros, epistaxis, taxis, topotaxis, kulturheros). Like Minderung with `` after each pattern (`s` after ~).
    declension!("heros", 5, "~s", like Minderung with "", "s" after "~";
    ),
    // Graduale: 5 words (pontifikale, graduale, internationale, zeremoniale, rationale). Like Owrag with `~` after each pattern (`~n` after i).
    declension!("graduale", 5, "~~", like Owrag with "~", "~n" after "i";
    ),
    // Bettcouch: 5 words (bettcouch, anch, couchpotato, viehranch, pferderanch). Like Platte, except in 3 cells: nom pl, gen pl, dat pl.
    declension!("bettcouch", 5, "~", like Platte;
    nom: _, "~s|~es";
    gen_: _, "~es|~s";
    dat: _, "~s|~es";
    ),
    // Kaktus: 5 words (kaktus, duktus, olfaktus, feigenkaktus, blattkaktus). Like Chauvinismus, except in 3 cells: nom pl, gen sg, dat pl.
    declension!("kaktus", 5, "~us", [gender: Masculine], like Chauvinismus;
    nom: _, "~een|~usse";
    gen_: "~us|~usses", _;
    dat: _, "~een|~ussen";
    ),
    // Modus: 4 words (fundus, spundus, suskityrannus, yutyrannus). Like Owrag with `` after each pattern (`us` after ~).
    declension!("modus", 4, "~us", [gender: Masculine], like Owrag with "", "us" after "~";
    ),
    // Apfel: 4 words (apfel, appel, acker, aiw). Like Platte, except in 4 cells: nom sg, nom pl, gen sg, dat pl.
    declension!("apfel", 4, "a~", [gender: Masculine], like Platte;
    nom: "a~", "ä~";
    gen_: "a~s", _;
    dat: _, "ä~n";
    ),
    // Embryo: 4 words (embryo, gayo, zenturio, komedo). Like Hündin, except in 2 cells: dat sg, acc sg.
    declension!("embryo", 4, "~", like Hündin;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Pater: 4 words (pater, frater, jesuitenpater, konfrater). Like Dinucleotid with `e~` after each pattern (`~s` after e), except in 2 cells: nom pl, dat pl.
    declension!("pater", 4, "~e~", [gender: Masculine], like Dinucleotid with "e~", "~s" after "e";
    nom: _, "~~es";
    dat: _, "~~es";
    ),
    // Dinucleotid: 4 words (dinucleotid, mononucleotid, polynucleotid, ribonucleotid). Like Minderung, except in 1 cell: gen sg.
    declension!("dinucleotid", 4, "~", [gender: Neuter], like Minderung;
    gen_: "~e", _;
    ),
    // Erhaltungszustand: 4 words (spannungszustand, belagerungszustand, erhaltungszustand, ausgangszustand).
    declension!("erhaltungszustand", 4, "~s~a~", [gender: Masculine];
    stem sg: "~s~a~- like tag";
    stem pl: "~~ä~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Marend: 4 words (marend, pelmen, somal, silowik). Like Owrag, except in 2 cells: dat sg, acc sg.
    declension!("marend", 4, "~", like Owrag;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Kipppunkt: 4 words (liebesakt, kipppunkt, kippunkt, kipp-punkt). Like Tag, except in 1 cell: gen sg.
    declension!("kipppunkt", 4, "~", [gender: Masculine], like Tag;
    gen_: "~e|~es", _;
    ),
    // Freie: 4 words (freie, harmonische, aranese, sinnesphysiologe). Like Hausgenosse, except in 1 cell: acc sg.
    declension!("freie", 4, "~", like Hausgenosse;
    acc: derived, _;
    ),
    // Slash: 4 words (slash, spielekanon, fächerkanon, wertekanon). Like Bettcouch, except in 2 cells: dat sg, acc sg.
    declension!("slash", 4, "~", [gender: Masculine], like Bettcouch;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Emissionsverb: 4 words (emissionsverb, visegrád-staat, eu-staat, gus-staat). Like Ohr, except in 1 cell: dat sg.
    declension!("emissionsverb", 4, "~", like Ohr;
    dat: "~e|~", _;
    ),
    // Seemann: 4 words (seemann, fährmann, buschmann, stresemann). Like Landsmann, except in 1 cell: gen sg.
    declension!("seemann", 4, "~mann", [gender: Masculine], like Landsmann;
    gen_: "~manns|~mannes", _;
    ),
    // Ballsaal: 3 words (ballsaal, kinosaal, palastsaal). Like Leuchtkraft, except in 2 cells: dat sg, acc sg.
    declension!("ballsaal", 3, "~aa~", [gender: Masculine], like Leuchtkraft;
    stem sg: "~aa~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Polis: 3 words (sporn, polis, dexiosis). Like Causa with `~` after each pattern.
    declension!("polis", 3, "~~", like Causa with "~";
    ),
    // Antioxidans: 3 words (antioxidans, antikoagulans, determinans). Like Platte with `s` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("antioxidans", 3, "~s", [gender: Neuter], like Platte with "s";
    nom: _, "~tien";
    dat: _, "~tien";
    ),
    // Prinzess: 3 words (prinzess, obersächsisch, quattrocentist). Like Pilot, except in 1 cell: acc sg.
    declension!("prinzess", 3, "~", like Pilot;
    acc: derived, _;
    ),
    // Codex: 3 words (codex, pollex, vertex). Like Owrag with `c~s` after each pattern (`~x` after ~).
    declension!("codex", 3, "~~x", [gender: Masculine], like Owrag with "c~s", "~x" after "~";
    ),
    // Vigil: 3 words (vigil, epithel, antezedenz). Like Spielmaterial, except in 1 cell: gen sg.
    declension!("vigil", 3, "~", like Spielmaterial;
    gen_: "~", _;
    ),
    // Kursus: 3 words (kursus, sprachkursus, abendkursus). Like Klimax with `` after each pattern (`us` after ~).
    declension!("kursus", 3, "~us", [gender: Masculine], like Klimax with "", "us" after "~";
    ),
    // Profoss: 3 words (steinmetz, sauhirt, profoss). Like Pilot, except in 1 cell: nom pl.
    declension!("profoss", 3, "~", [gender: Masculine], like Pilot;
    nom: _, "~e|~en";
    ),
    // Tory: 3 words (tupperparty, tory, brony). Like Owrag with `es` after each pattern (`y` after ~), except in 1 cell: gen sg.
    declension!("tory", 3, "~y", like Owrag with "es", "y" after "~";
    gen_: "~ys", _;
    ),
    // Soma: 3 words (soma, xeroderma, zytosoma). Like Lemma, except in 1 cell: gen sg.
    declension!("soma", 3, "~", [gender: Neuter], like Lemma;
    gen_: "~|~s", _;
    ),
    // Azymon: 3 words (anantapodoton, azymon, eidolon). Like Rom with `` after each pattern (`on` after ~), except in 1 cell: gen sg.
    declension!("azymon", 3, "~on", [gender: Neuter], like Rom with "", "on" after "~";
    gen_: "~on|~ons", _;
    ),
    // Schängelche: 3 words (schängelche, krebbelche, fylke). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("schängelche", 3, "~", [gender: Neuter], like Platte;
    stem pl: "~r- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Kalfaterer: 3 words (sicherheitsroboter, kalfaterer, kampfroboter). Like Lager, except in 1 cell: acc sg.
    declension!("kalfaterer", 3, "~", [gender: Masculine], like Lager;
    acc: "~n", _;
    ),
    // Narrenattribut: 3 words (narrenattribut, südafrikaurlaub, fischerei-verein). Like Tag, except in 2 cells: dat sg, acc pl.
    declension!("narrenattribut", 3, "~", like Tag;
    dat: derived, _;
    acc: _, "~";
    ),
    // Labrum: 3 words (labrum, anakrusis, novilunium). Like Platte with `ˇ` after each pattern.
    declension!("labrum", 3, "~ˇ", like Platte with "ˇ";
    ),
];
