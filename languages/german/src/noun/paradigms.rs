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
    /// Like `platte`: 43,424 words.
    Platte,
    /// Like `lager`: 20,964 words.
    Lager,
    /// Like `tag`: 15,684 words.
    Tag,
    /// Like `stein`: 8,210 words.
    Stein,
    /// Like `hündin`: 6,990 words.
    Hündin,
    /// Like `kanon`: 5,620 words.
    Kanon,
    /// Like `einsatz`: 4,726 words.
    Einsatz,
    /// Like `leben`: 3,775 words.
    Leben,
    /// Like `minderung`: 3,583 words.
    Minderung,
    /// Like `pilot`: 2,056 words.
    Pilot,
    /// Like `fuchs`: 1,907 words.
    Fuchs,
    /// Like `band`: 1,724 words.
    Band,
    /// Like `action`: 1,369 words.
    Action,
    /// Like `hausgenosse`: 1,252 words.
    Hausgenosse,
    /// Like `bild`: 1,121 words.
    Bild,
    /// Like `scham`: 1,093 words.
    Scham,
    /// Like `korb`: 967 words.
    Korb,
    /// Like `blauer`: 943 words.
    Blauer,
    /// Like `langohr`: 929 words.
    Langohr,
    /// Like `leuchtkraft`: 864 words.
    Leuchtkraft,
    /// Like `kasten`: 635 words.
    Kasten,
    /// Like `loch`: 573 words.
    Loch,
    /// Like `impressum`: 558 words.
    Impressum,
    /// Like `wurm`: 540 words.
    Wurm,
    /// Like `linke`: 475 words.
    Linke,
    /// Like `anhang`: 426 words.
    Anhang,
    /// Like `zerwürfnis`: 414 words.
    Zerwürfnis,
    /// Like `kunst`: 414 words.
    Kunst,
    /// Like `lava`: 400 words.
    Lava,
    /// Like `ohr`: 391 words.
    Ohr,
    /// Like `chauvinismus`: 359 words.
    Chauvinismus,
    /// Like `auge`: 357 words.
    Auge,
    /// Like `rom`: 339 words.
    Rom,
    /// Like `hammer`: 299 words.
    Hammer,
    /// Like `phönix`: 203 words.
    Phönix,
    /// Like `zirkus`: 201 words.
    Zirkus,
    /// Like `name`: 193 words.
    Name,
    /// Like `zentrum`: 177 words.
    Zentrum,
    /// Like `boden`: 175 words.
    Boden,
    /// Like `spielmaterial`: 167 words.
    Spielmaterial,
    /// Like `bau`: 152 words.
    Bau,
    /// Like `rammbock`: 139 words.
    Rammbock,
    /// Like `guß`: 138 words.
    Guß,
    /// Like `schwung`: 129 words.
    Schwung,
    /// Like `kokos`: 126 words.
    Kokos,
    /// Like `thema`: 117 words.
    Thema,
    /// Like `lexikon`: 116 words.
    Lexikon,
    /// Like `votum`: 115 words.
    Votum,
    /// Like `reichtum`: 108 words.
    Reichtum,
    /// Like `pyxis`: 106 words.
    Pyxis,
    /// Like `start`: 106 words.
    Start,
    /// Like `ganzes`: 104 words.
    Ganzes,
    /// Like `spital`: 100 words.
    Spital,
    /// Like `geschlecht`: 94 words.
    Geschlecht,
    /// Like `vogel`: 89 words.
    Vogel,
    /// Like `tagesdosis`: 83 words.
    Tagesdosis,
    /// Like `konto`: 81 words.
    Konto,
    /// Like `osmium`: 80 words.
    Osmium,
    /// Like `haß`: 78 words.
    Haß,
    /// Like `billett`: 78 words.
    Billett,
    /// Like `basis`: 51 words.
    Basis,
    /// Like `vorbau`: 51 words.
    Vorbau,
    /// Like `großmutter`: 49 words.
    Großmutter,
    /// Like `mythos`: 49 words.
    Mythos,
    /// Like `ohrloch`: 48 words.
    Ohrloch,
    /// Like `saal`: 48 words.
    Saal,
    /// Like `causa`: 45 words.
    Causa,
    /// Like `ganglion`: 43 words.
    Ganglion,
    /// Like `power`: 43 words.
    Power,
    /// Like `putto`: 40 words.
    Putto,
    /// Like `lemma`: 39 words.
    Lemma,
    /// Like `platt`: 38 words.
    Platt,
    /// Like `herr`: 36 words.
    Herr,
    /// Like `tochter`: 24 words.
    Tochter,
    /// Like `ablaß`: 24 words.
    Ablaß,
    /// Like `not`: 21 words.
    Not,
    /// Like `aetosaurus`: 21 words.
    Aetosaurus,
    /// Like `siemens`: 20 words.
    Siemens,
    /// Like `sporophyt`: 20 words.
    Sporophyt,
    /// Like `eiersandwich`: 20 words.
    Eiersandwich,
    /// Like `landsmann`: 20 words.
    Landsmann,
    /// Like `muß`: 19 words.
    Muß,
    /// Like `eis`: 19 words.
    Eis,
    /// Like `neutrum`: 18 words.
    Neutrum,
    /// Like `indiz`: 18 words.
    Indiz,
    /// Like `rindvieh`: 17 words.
    Rindvieh,
    /// Like `gravis`: 17 words.
    Gravis,
    /// Like `quinquagesima`: 15 words.
    Quinquagesima,
    /// Like `miss`: 15 words.
    Miss,
    /// Like `polio`: 14 words.
    Polio,
    /// Like `schloß`: 14 words.
    Schloß,
    /// Like `bailo`: 14 words.
    Bailo,
    /// Like `apex`: 14 words.
    Apex,
    /// Like `glace`: 13 words.
    Glace,
    /// Like `crash`: 13 words.
    Crash,
    /// Like `faß`: 12 words.
    Faß,
    /// Like `genitale`: 12 words.
    Genitale,
    /// Like `pharmazeutik`: 12 words.
    Pharmazeutik,
    /// Like `vitiligo`: 11 words.
    Vitiligo,
    /// Like `herz`: 10 words.
    Herz,
    /// Like `matrix`: 10 words.
    Matrix,
    /// Like `gondoliere`: 10 words.
    Gondoliere,
    /// Like `wettbewerbsvorteil`: 10 words.
    Wettbewerbsvorteil,
    /// Like `präsens`: 9 words.
    Präsens,
    /// Like `gravamen`: 9 words.
    Gravamen,
    /// Like `eisklima`: 9 words.
    Eisklima,
    /// Like `druckbuchstabe`: 8 words.
    Druckbuchstabe,
    /// Like `zagel`: 8 words.
    Zagel,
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
    /// Like `fiduz`: 8 words.
    Fiduz,
    /// Like `chassid`: 8 words.
    Chassid,
    /// Like `abt`: 8 words.
    Abt,
    /// Like `kappes`: 7 words.
    Kappes,
    /// Like `helix`: 7 words.
    Helix,
    /// Like `yeoman`: 7 words.
    Yeoman,
    /// Like `alija`: 7 words.
    Alija,
    /// Like `geschoß`: 6 words.
    Geschoß,
    /// Like `sephardi`: 6 words.
    Sephardi,
    /// Like `dressman`: 6 words.
    Dressman,
    /// Like `mehrzweck`: 6 words.
    Mehrzweck,
    /// Like `frauenherz`: 6 words.
    Frauenherz,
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
    /// Like `korpus`: 5 words.
    Korpus,
    /// Like `glottis`: 5 words.
    Glottis,
    /// Like `hook`: 5 words.
    Hook,
    /// Like `marend`: 5 words.
    Marend,
    /// Like `straß`: 5 words.
    Straß,
    /// Like `zane`: 5 words.
    Zane,
    /// Like `griwna`: 5 words.
    Griwna,
    /// Like `heros`: 5 words.
    Heros,
    /// Like `graduale`: 5 words.
    Graduale,
    /// Like `apfel`: 4 words.
    Apfel,
    /// Like `pater`: 4 words.
    Pater,
    /// Like `dinucleotid`: 4 words.
    Dinucleotid,
    /// Like `erhaltungszustand`: 4 words.
    Erhaltungszustand,
    /// Like `kipppunkt`: 4 words.
    Kipppunkt,
    /// Like `freie`: 4 words.
    Freie,
    /// Like `slash`: 4 words.
    Slash,
    /// Like `emissionsverb`: 4 words.
    Emissionsverb,
    /// Like `fluor`: 4 words.
    Fluor,
    /// Like `kaktus`: 4 words.
    Kaktus,
    /// Like `bettcouch`: 4 words.
    Bettcouch,
    /// Like `embryo`: 3 words.
    Embryo,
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
    /// Like `pharynx`: 3 words.
    Pharynx,
    /// Like `profoss`: 3 words.
    Profoss,
    /// Like `tory`: 3 words.
    Tory,
    /// Like `soma`: 3 words.
    Soma,
    /// Like `azymon`: 3 words.
    Azymon,
    /// Like `kalfaterer`: 3 words.
    Kalfaterer,
    /// Like `narrenattribut`: 3 words.
    Narrenattribut,
    /// Like `modus`: 2 words.
    Modus,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 165] = [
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
        Declension::Action,
        Declension::Hausgenosse,
        Declension::Bild,
        Declension::Scham,
        Declension::Korb,
        Declension::Blauer,
        Declension::Langohr,
        Declension::Leuchtkraft,
        Declension::Kasten,
        Declension::Loch,
        Declension::Impressum,
        Declension::Wurm,
        Declension::Linke,
        Declension::Anhang,
        Declension::Zerwürfnis,
        Declension::Kunst,
        Declension::Lava,
        Declension::Ohr,
        Declension::Chauvinismus,
        Declension::Auge,
        Declension::Rom,
        Declension::Hammer,
        Declension::Phönix,
        Declension::Zirkus,
        Declension::Name,
        Declension::Zentrum,
        Declension::Boden,
        Declension::Spielmaterial,
        Declension::Bau,
        Declension::Rammbock,
        Declension::Guß,
        Declension::Schwung,
        Declension::Kokos,
        Declension::Thema,
        Declension::Lexikon,
        Declension::Votum,
        Declension::Reichtum,
        Declension::Pyxis,
        Declension::Start,
        Declension::Ganzes,
        Declension::Spital,
        Declension::Geschlecht,
        Declension::Vogel,
        Declension::Tagesdosis,
        Declension::Konto,
        Declension::Osmium,
        Declension::Haß,
        Declension::Billett,
        Declension::Basis,
        Declension::Vorbau,
        Declension::Großmutter,
        Declension::Mythos,
        Declension::Ohrloch,
        Declension::Saal,
        Declension::Causa,
        Declension::Ganglion,
        Declension::Power,
        Declension::Putto,
        Declension::Lemma,
        Declension::Platt,
        Declension::Herr,
        Declension::Tochter,
        Declension::Ablaß,
        Declension::Not,
        Declension::Aetosaurus,
        Declension::Siemens,
        Declension::Sporophyt,
        Declension::Eiersandwich,
        Declension::Landsmann,
        Declension::Muß,
        Declension::Eis,
        Declension::Neutrum,
        Declension::Indiz,
        Declension::Rindvieh,
        Declension::Gravis,
        Declension::Quinquagesima,
        Declension::Miss,
        Declension::Polio,
        Declension::Schloß,
        Declension::Bailo,
        Declension::Apex,
        Declension::Glace,
        Declension::Crash,
        Declension::Faß,
        Declension::Genitale,
        Declension::Pharmazeutik,
        Declension::Vitiligo,
        Declension::Herz,
        Declension::Matrix,
        Declension::Gondoliere,
        Declension::Wettbewerbsvorteil,
        Declension::Präsens,
        Declension::Gravamen,
        Declension::Eisklima,
        Declension::Druckbuchstabe,
        Declension::Zagel,
        Declension::Bocher,
        Declension::Numerale,
        Declension::Ciabatta,
        Declension::Syndikus,
        Declension::Kleinvieh,
        Declension::Fiduz,
        Declension::Chassid,
        Declension::Abt,
        Declension::Kappes,
        Declension::Helix,
        Declension::Yeoman,
        Declension::Alija,
        Declension::Geschoß,
        Declension::Sephardi,
        Declension::Dressman,
        Declension::Mehrzweck,
        Declension::Frauenherz,
        Declension::Häs,
        Declension::Kumyß,
        Declension::Bütterken,
        Declension::Genus,
        Declension::Repräsentativsystem,
        Declension::Korpus,
        Declension::Glottis,
        Declension::Hook,
        Declension::Marend,
        Declension::Straß,
        Declension::Zane,
        Declension::Griwna,
        Declension::Heros,
        Declension::Graduale,
        Declension::Apfel,
        Declension::Pater,
        Declension::Dinucleotid,
        Declension::Erhaltungszustand,
        Declension::Kipppunkt,
        Declension::Freie,
        Declension::Slash,
        Declension::Emissionsverb,
        Declension::Fluor,
        Declension::Kaktus,
        Declension::Bettcouch,
        Declension::Embryo,
        Declension::Ballsaal,
        Declension::Polis,
        Declension::Antioxidans,
        Declension::Prinzess,
        Declension::Codex,
        Declension::Vigil,
        Declension::Pharynx,
        Declension::Profoss,
        Declension::Tory,
        Declension::Soma,
        Declension::Azymon,
        Declension::Kalfaterer,
        Declension::Narrenattribut,
        Declension::Modus,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 165] = [
    // Platte: 43,424 words (eu, uhr, schadenfreude, pr, w, bestellung).
    declension!("platte", 43424, "~", [gender: Feminine];
    stem sg: "~- like platte";
    stem pl: "~n- like platte";
    gen_: _, derived;
    dat: derived, _;
    acc: derived, derived;
    ),
    // Lager: 20,964 words (september, dezember, taiwaner, possessivpronomen, papierflieger, nachtwächter). Like Platte, except in 3 cells: nom pl, dat sg, acc sg.
    declension!("lager", 20964, "~", like Platte;
    stem sg: "~- like lager";
    nom: _, "~";
    dat: derived, _;
    acc: derived, _;
    ),
    // Tag: 15,684 words (samstag, parlament, fisch, schaf, nilpferd, flusspferd). Like Platte, except in 3 cells: gen pl, acc sg, acc pl.
    declension!("tag", 15684, "~", like Platte;
    stem sg: "~- like tag";
    stem pl: "~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Stein: 8,210 words (german, muslim, sonnabend, honig, milan, pakistani). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("stein", 8210, "~", like Lager;
    stem pl: "~e- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Hündin: 6,990 words (ärztin, freundin, ehegattin, gattin, sekretärin, heldin). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("hündin", 6990, "~", [gender: Feminine], like Platte;
    stem pl: "~nen- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Kanon: 5,620 words (ram, am, ufo, mg, pb, moslem). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("kanon", 5620, "~", like Lager;
    stem pl: "~s- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Einsatz: 4,726 words (schneeball, zahn, zahnarzt, raum, schatz, zusammenklang).
    declension!("einsatz", 4726, "~a~", [gender: Masculine];
    stem sg: "~a~- like tag";
    stem pl: "~ä~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Leben: 3,775 words (wermut, eskimo, ampere, anime, axolotl, blau). Like Lager, except in 1 cell: dat pl.
    declension!("leben", 3775, "~", like Lager;
    dat: _, "~";
    ),
    // Minderung: 3,583 words (wv, vl, as-dur, h-dur, monotheismus, vandalismus). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("minderung", 3583, "~", like Platte;
    stem pl: "~en- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Pilot: 2,056 words (christ, präsident, narr, buddhist, gigant, islamist). Like Minderung.
    declension!("pilot", 2056, "~", [gender: Masculine], like Minderung;
    stem sg: "~- like pilot";
    ),
    // Fuchs: 1,907 words (ehebruch, fuchs, zug, aufzug, turm, fuß).
    declension!("fuchs", 1907, "~u~", [gender: Masculine];
    stem sg: "~u~- like tag";
    stem pl: "~ü~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Band: 1,724 words (haus, schiebedach, kraut, glücksrad, wald, blatt). Like Einsatz, except in 2 cells: gen pl, acc pl.
    declension!("band", 1724, "~a~", like Einsatz;
    stem pl: "~ä~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Action: 1,369 words (led, dvd, aborigine, prosecco, jodhpur, armut). Like Kanon, except in 1 cell: gen sg.
    declension!("action", 1369, "~", like Kanon;
    gen_: "~", _;
    ),
    // Hausgenosse: 1,252 words (chinese, nepalese, togolese, hesse, baske, affe). Like Platte, except in 3 cells: gen sg, dat sg, acc sg.
    declension!("hausgenosse", 1252, "~", [gender: Masculine], like Platte;
    gen_: "~n", _;
    dat: "~n", _;
    acc: "~n", _;
    ),
    // Bild: 1,121 words (zeitgeist, geist, licht, bild, brett, ei). Like Tag, except in 2 cells: gen pl, acc pl.
    declension!("bild", 1121, "~", like Tag;
    stem pl: "~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Scham: 1,093 words (a, f, y, o, aids, se). Like Leben, except in 1 cell: gen sg.
    declension!("scham", 1093, "~", like Leben;
    gen_: "~", _;
    ),
    // Korb: 967 words (kopf, dummkopf, block, bock, borg, frost).
    declension!("korb", 967, "~o~", [gender: Masculine];
    stem sg: "~o~- like tag";
    stem pl: "~ö~e- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Blauer: 943 words (homosexueller, deutscher, windischer, süßer, federweißer, lieber). Like Hausgenosse, except in 4 cells: nom sg, nom pl, gen pl, dat sg.
    declension!("blauer", 943, "~r", [gender: Masculine], like Hausgenosse;
    nom: "~r", "~";
    gen_: _, "~r";
    dat: "~m", _;
    ),
    // Langohr: 929 words (aggressor, agitator, alligator, asthma, autor, boson). Like Stein, except in 1 cell: nom pl.
    declension!("langohr", 929, "~", like Stein;
    nom: _, "~en";
    ),
    // Leuchtkraft: 864 words (stadt, nacht, sau, bank, gans, hand). Like Quinquagesima with `~` after each pattern (`~e` after ä), except in 1 cell: dat pl.
    declension!("leuchtkraft", 864, "~a~", [gender: Feminine], like Quinquagesima with "~", "~e" after "ä";
    dat: _, "~ä~en";
    ),
    // Kasten: 635 words (garten, baden, fasten, laden, kindergarten, schaden). Like Leuchtkraft, except in 4 cells: gen pl, dat sg, acc sg, acc pl.
    declension!("kasten", 635, "~a~", like Leuchtkraft;
    stem sg: "~a~- like lager";
    stem pl: "~ä~- like platte";
    gen_: _, derived;
    dat: derived, _;
    acc: derived, derived;
    ),
    // Loch: 573 words (vorhängeschloss, loch, wort, herrenvolk, arschloch, holz). Like Korb, except in 2 cells: gen pl, acc pl.
    declension!("loch", 573, "~o~", like Korb;
    stem pl: "~ö~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Impressum: 558 words (impressum, elysium, americium, aquarium, atrium, auditorium). Like Stein with `ˇ` after each pattern (`nˇ` after e).
    declension!("impressum", 558, "~ˇ", [gender: Neuter], like Stein with "ˇ", "nˇ" after "e";
    ),
    // Wurm: 540 words (buch, übersetzungswörterbuch, wörterbuch, wurm, gut, knoblauch). Like Fuchs, except in 2 cells: gen pl, acc pl.
    declension!("wurm", 540, "~u~", like Fuchs;
    stem pl: "~ü~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Linke: 475 words (arme, deutsche, homosexuelle, variable, obdachlose, alte). Like Lager, except in 3 cells: gen sg, gen pl, dat sg.
    declension!("linke", 475, "~", [gender: Feminine], like Lager;
    gen_: "~r", "~r";
    dat: "~r", _;
    ),
    // Anhang: 426 words (gaul, zugzwang, geschäftsablauf, waffenstillstand, eckzahn, stuhlgang). Like Quinquagesima with `~` after each pattern (`~e` after ä), except in 2 cells: gen sg, dat pl.
    declension!("anhang", 426, "~a~", [gender: Masculine], like Quinquagesima with "~", "~e" after "ä";
    gen_: "~a~s", _;
    dat: _, "~ä~en";
    ),
    // Zerwürfnis: 414 words (as, autobus, omnibus, bus, bambus, maas). Like Platte, except in 4 cells: gen sg, gen pl, dat sg, acc pl.
    declension!("zerwürfnis", 414, "~", like Platte;
    stem pl: "~se- like lager";
    gen_: "~ses", derived;
    dat: "~|~se", _;
    acc: _, derived;
    ),
    // Kunst: 414 words (kuh, sehnsucht, frucht, erdnuss, bratwurst, lust). Like Platte with `u~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("kunst", 414, "~u~", [gender: Feminine], like Platte with "u~";
    nom: _, "~ü~e";
    dat: _, "~ü~en";
    ),
    // Lava: 400 words (lyssa, tara, agenda, algebra, ambrosia, aura). Like Minderung with `` after each pattern (`a` after ~).
    declension!("lava", 400, "~a", [gender: Feminine], like Minderung with "", "a" after "~";
    ),
    // Ohr: 391 words (weltschmerz, schmerz, aug, ohr, gör, magnet). Like Tag, except in 1 cell: nom pl.
    declension!("ohr", 391, "~", like Tag;
    nom: _, "~en";
    ),
    // Chauvinismus: 359 words (kapitalismus, analphabetismus, chiasmus, virus, marxismus, atavismus). Like Minderung with `` after each pattern (`us` after ~).
    declension!("chauvinismus", 359, "~us", [gender: Masculine], like Minderung with "", "us" after "~";
    ),
    // Auge: 357 words (auge, jade, jul, karaoke, satyr, see). Like Platte, except in 2 cells: dat sg, acc sg.
    declension!("auge", 357, "~", like Platte;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Rom: 339 words (rom, vakuum, laudanum, maximum, minimum, optimum). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("rom", 339, "~", [gender: Neuter], like Lager;
    stem pl: "~a- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Hammer: 299 words (vater, hammer, nagel, erdapfel, handel, schnabel). Like Quinquagesima with `~` after each pattern (`~n` after ä), except in 2 cells: nom pl, gen sg.
    declension!("hammer", 299, "~a~", like Quinquagesima with "~", "~n" after "ä";
    nom: _, "~ä~";
    gen_: "~a~s", _;
    ),
    // Phönix: 203 words (april, märz, august, gross, nichts, pentagon). Like Stein, except in 1 cell: gen sg.
    declension!("phönix", 203, "~", like Stein;
    gen_: "~", _;
    ),
    // Zirkus: 201 words (exodus, mercedes, abakus, albatros, bonus, circus). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("zirkus", 201, "~", like Platte;
    stem pl: "~se- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Name: 193 words (eigenname, name, kurzname, buchstabe, funke, gedanke). Like Hausgenosse, except in 1 cell: gen sg.
    declension!("name", 193, "~", [gender: Masculine], like Hausgenosse;
    gen_: "~ns", _;
    ),
    // Zentrum: 177 words (album, aluminium, bohrium, cadmium, californium, europium). Like Minderung with `` after each pattern (`um` after ~), except in 1 cell: gen sg.
    declension!("zentrum", 177, "~um", like Minderung with "", "um" after "~";
    gen_: "~ums", _;
    ),
    // Boden: 175 words (boden, fußboden, bogen, backofen, teppichboden, dachboden). Like Korb, except in 4 cells: gen pl, dat sg, acc sg, acc pl.
    declension!("boden", 175, "~o~", [gender: Masculine], like Korb;
    stem sg: "~o~- like lager";
    stem pl: "~ö~- like platte";
    gen_: _, derived;
    dat: derived, _;
    acc: derived, derived;
    ),
    // Spielmaterial: 167 words (material, partizip, filmmaterial, reptil, myzel, kapital). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("spielmaterial", 167, "~", like Lager;
    stem pl: "~ien- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Bau: 152 words (bau, ackerbau, ozonabbau, automobilbau, flugzeugbau, fahrzeugbau). Like Platte, except in 3 cells: gen sg, gen pl, acc pl.
    declension!("bau", 152, "~", [gender: Masculine], like Platte;
    stem pl: "~ten- like platte";
    gen_: "~es|~s", derived;
    acc: _, derived;
    ),
    // Rammbock: 139 words (tenor, bahnhof, erzbischof, herzog, koch, floh). Like Korb, except in 2 cells: dat sg, acc sg.
    declension!("rammbock", 139, "~o~", like Korb;
    stem sg: "~o~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Guß: 138 words (schluß, guß, fluß, genuß, abfluß, brennschluß).
    declension!("guß", 138, "~uß", [gender: Masculine];
    stem sg: "~u- like guß";
    stem pl: "~üsse- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Schwung: 129 words (schwung, seehund, fahrstuhl, einspruch, leuchtturm, überdruck). Like Kunst, except in 2 cells: dat sg, acc sg.
    declension!("schwung", 129, "~u~", [gender: Masculine], like Kunst;
    stem sg: "~u~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Kokos: 126 words (anus, hippocampus, incubus, radius, stimulus, terminus). Like Platte with `s` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("kokos", 126, "~s", [gender: Masculine], like Platte with "s";
    nom: _, "~i";
    dat: _, "~i";
    ),
    // Thema: 117 words (aroma, charisma, dogma, drama, magma, melodrama). Like Minderung with `` after each pattern (`a` after ~), except in 1 cell: gen sg.
    declension!("thema", 117, "~a", [gender: Neuter], like Minderung with "", "a" after "~";
    gen_: "~as", _;
    ),
    // Lexikon: 116 words (lexikon, macron, mitochondrion, oxymoron, xenon, periastron). Like Rom with `` after each pattern (`on` after ~), except in 1 cell: gen sg.
    declension!("lexikon", 116, "~on", [gender: Neuter], like Rom with "", "on" after "~";
    gen_: "~ons", _;
    ),
    // Votum: 115 words (einfallsreichtum, konsum, neolithikum, gottesgnadentum, knochenwachstum, schiitentum). Like Rom with `` after each pattern (`um` after ~), except in 1 cell: gen sg.
    declension!("votum", 115, "~um", like Rom with "", "um" after "~";
    gen_: "~ums", _;
    ),
    // Reichtum: 108 words (bruder, gefahrgut, reichtum, stiefbruder, priapswurm, halbbruder). Like Wurm, except in 2 cells: dat sg, acc sg.
    declension!("reichtum", 108, "~u~", like Wurm;
    stem sg: "~u~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Pyxis: 106 words (epiglottis, pyxis, apsis, appendizitis, sinusitis, balanitis). Like Platte with `s` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("pyxis", 106, "~s", [gender: Feminine], like Platte with "s";
    nom: _, "~den";
    dat: _, "~den";
    ),
    // Start: 106 words (start, blankett, projektstart, sprachtest, kartoffelomelett, eignungstest). Like Bau, except in 3 cells: nom pl, gen pl, dat pl.
    declension!("start", 106, "~", like Bau;
    nom: _, "~s|~e";
    gen_: _, "~e|~s";
    dat: _, "~s|~en";
    ),
    // Ganzes: 104 words (adlerjunges, schwanenjunges, junges, neugeborenes, vielfaches, immaterielles). Like Blauer, except in 2 cells: nom sg, acc sg.
    declension!("ganzes", 104, "~s", [gender: Neuter], like Blauer;
    nom: "~s", _;
    acc: derived, _;
    ),
    // Spital: 100 words (fahrrad, geschmack, schwimmbad, unkraut, goalmann, dreirad). Like Quinquagesima with `~` after each pattern (`~er` after ä), except in 2 cells: gen sg, dat pl.
    declension!("spital", 100, "~a~", like Quinquagesima with "~", "~er" after "ä";
    gen_: "~a~s", _;
    dat: _, "~ä~ern";
    ),
    // Geschlecht: 94 words (regiment, ski, geschlecht, schalenwild, abblendlicht, spiegelei). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("geschlecht", 94, "~", like Lager;
    stem pl: "~er- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Vogel: 89 words (vogel, watvogel, greifvogel, kloster, kanarienvogel, eisvogel). Like Boden, except in 2 cells: gen pl, acc pl.
    declension!("vogel", 89, "~o~", like Boden;
    stem pl: "~ö~- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Tagesdosis: 83 words (analysis, atlas, skepsis, katharsis, gnosis, tagesdosis). Like Minderung with `ˇ` after each pattern.
    declension!("tagesdosis", 83, "~ˇ", [gender: Feminine], like Minderung with "ˇ";
    ),
    // Konto: 81 words (risiko, konto, szenario, fresko, benutzerkonto, bankkonto). Like Minderung with `` after each pattern (`o` after ~), except in 1 cell: gen sg.
    declension!("konto", 81, "~o", like Minderung with "", "o" after "~";
    gen_: "~os", _;
    ),
    // Osmium: 80 words (darmstadtium, dubnium, einsteinium, fermium, gadolinium, germanium). Like Lager with `ˇ` after each pattern.
    declension!("osmium", 80, "~ˇ", [gender: Neuter], like Lager with "ˇ";
    ),
    // Haß: 78 words (haß, abszeß, bräunungsprozeß, judenhaß, geschoß, prozeß). Like Zerwürfnis with `ˇ` after each pattern.
    declension!("haß", 78, "~ˇ", like Zerwürfnis with "ˇ";
    ),
    // Billett: 78 words (billet, deck, toast, wohl, hungerstreik, börsencrash). Like Tag, except in 2 cells: gen pl, acc pl.
    declension!("billett", 78, "~", like Tag;
    stem pl: "~s- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Basis: 51 words (amaryllis, basis, galaxis, genesis, praxis, synopsis). Like Minderung with `` after each pattern (`is` after ~).
    declension!("basis", 51, "~is", like Minderung with "", "is" after "~";
    ),
    // Vorbau: 51 words (mastodon, altbau, vorbau, landbau, maschinenbau, kupferbergbau). Like Bau, except in 2 cells: dat sg, acc sg.
    declension!("vorbau", 51, "~", like Bau;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Großmutter: 49 words (puffmutter, mutter, großmutter, schwiegermutter, urgroßmutter, stiefmutter). Like Platte with `u~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("großmutter", 49, "~u~", [gender: Feminine], like Platte with "u~";
    nom: _, "~ü~";
    dat: _, "~ü~n";
    ),
    // Mythos: 49 words (chaos, mythos, kosmos, epos, amphiprostylos, pathos). Like Minderung with `` after each pattern (`os` after ~).
    declension!("mythos", 49, "~os", like Minderung with "", "os" after "~";
    ),
    // Ohrloch: 48 words (sommerloch, nebelhorn, herrgott, fachwort, affenarschloch, gebirgsdorf). Like Loch, except in 2 cells: dat sg, acc sg.
    declension!("ohrloch", 48, "~o~", like Loch;
    stem sg: "~o~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Saal: 48 words (saal, prunksaal, operationssaal, hörsaal, wartesaal, kursaal). Like Einsatz, except in 1 cell: acc sg.
    declension!("saal", 48, "~aa~", [gender: Masculine], like Einsatz;
    stem sg: "~aa~- like tag";
    acc: derived, _;
    ),
    // Causa: 45 words (amygdala, retina, supernova, interferon-gamma, causa, rosazea). Like Phönix, except in 1 cell: dat pl.
    declension!("causa", 45, "~", like Phönix;
    dat: _, "~e";
    ),
    // Ganglion: 43 words (ganglion, skioptikon, olympiastadion, idiotikon, distichon, akrostichon). Like Causa with `~` after each pattern (`o~` after ~), except in 1 cell: gen sg.
    declension!("ganglion", 43, "~o~", [gender: Neuter], like Causa with "~", "o~" after "~";
    gen_: "~o~s", _;
    ),
    // Power: 43 words (e, ave, michel, randale, power, zinkorganyle). Like Platte, except in 1 cell: nom pl.
    declension!("power", 43, "~", like Platte;
    nom: _, "~";
    ),
    // Putto: 40 words (tempo, mafioso, limoncello, paparazzo, scherzo, peperoncino). Like Marend with `` after each pattern (`o` after ~), except in 1 cell: gen sg.
    declension!("putto", 40, "~o", like Marend with "", "o" after "~";
    gen_: "~os", _;
    ),
    // Lemma: 39 words (schema, trauma, klima, lemma, weltklima, analemma). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("lemma", 39, "~", [gender: Neuter], like Lager;
    stem pl: "~ta- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Platt: 38 words (werkstatt, autoreparaturwerkstatt, statt, platt, walstatt, heimstatt). Like Quinquagesima with `~` after each pattern (`~en` after ä).
    declension!("platt", 38, "~a~", [gender: Feminine], like Quinquagesima with "~", "~en" after "ä";
    ),
    // Herr: 36 words (herr, lehnsherr, kriegsherr, feldherr, freiherr, schirmherr). Like Minderung, except in 3 cells: gen sg, dat sg, acc sg.
    declension!("herr", 36, "~", [gender: Masculine], like Minderung;
    gen_: "~n|~en", _;
    dat: "~n|~en", _;
    acc: "~n|~en", _;
    ),
    // Tochter: 24 words (tochter, schwiegertochter, stieftochter, königstochter, ziehtochter, bauerntochter). Like Platte with `o~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("tochter", 24, "~o~", [gender: Feminine], like Platte with "o~";
    nom: _, "~ö~";
    dat: _, "~ö~n";
    ),
    // Ablaß: 24 words (naß, ablaß, paß, anlaß, nachlaß, kwaß). Like Platte, except in 4 cells: nom sg, gen sg, gen pl, acc pl.
    declension!("ablaß", 24, "~aß", [gender: Masculine], like Platte;
    stem pl: "~ässe- like lager";
    nom: "~aß", _;
    gen_: "~asses", derived;
    acc: _, derived;
    ),
    // Not: 21 words (not, hungersnot, atemnot, seenot, zeitnot, noth). Like Platte with `o~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("not", 21, "~o~", [gender: Feminine], like Platte with "o~";
    nom: _, "~ö~e";
    dat: _, "~ö~en";
    ),
    // Aetosaurus: 21 words (dinosaurus, arizonasaurus, allosaurus, apatosaurus, brachiosaurus, stegosaurus). Like Platte with `us` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("aetosaurus", 21, "~us", [gender: Masculine], like Platte with "us";
    nom: _, "~ier";
    dat: _, "~iern";
    ),
    // Siemens: 20 words (siemens, stimulans, gottseibeiuns, ingrediens, formans, adjuvans). Like Platte with `s` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("siemens", 20, "~s", like Platte with "s";
    nom: _, "~zien";
    dat: _, "~zien";
    ),
    // Sporophyt: 20 words (karrierist, minorist, sporophyt, gametophyt, lithophyt, teydefink). Like Minderung, except in 1 cell: gen sg.
    declension!("sporophyt", 20, "~", [gender: Masculine], like Minderung;
    gen_: "~en", _;
    ),
    // Eiersandwich: 20 words (putensandwich, schinkensandwich, salamisandwich, wurstsandwich, steaksandwich, erdnussbuttersandwich). Like Platte, except in 4 cells: nom pl, gen sg, gen pl, dat pl.
    declension!("eiersandwich", 20, "~", [gender: Neuter], like Platte;
    nom: _, "~s|~es|~e";
    gen_: "~es|~|~s", "~es|~e|~s";
    dat: _, "~s|~es|~en";
    ),
    // Landsmann: 20 words (landsmann, feuerwehrmann, geschäftsmann, seemann, fährmann, hauptmann).
    declension!("landsmann", 20, "~mann", [gender: Masculine];
    stem sg: "~mann- like tag";
    stem pl: "~- like landsmann";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Muß: 19 words (erdnuß, muskatnuß, nuß, haselnuß, waschnuß, muß). Like Platte with `uß` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("muß", 19, "~uß", like Platte with "uß";
    nom: _, "~üsse";
    dat: _, "~üssen";
    ),
    // Eis: 19 words (eis, nein, fruchteis, packeis, kirsch, glatteis). Like Leben, except in 1 cell: acc sg.
    declension!("eis", 19, "~", like Leben;
    stem sg: "~- like eis";
    acc: derived, _;
    ),
    // Neutrum: 18 words (neutrum, publikum, antibiotikum, durchreisevisum, kuriosum, analgetikum). Like Rom with `ˇ` after each pattern.
    declension!("neutrum", 18, "~ˇ", [gender: Neuter], like Rom with "ˇ";
    ),
    // Indiz: 18 words (mineral, adverb, fossil, indiz, privileg, gründungsprivileg). Like Tag, except in 2 cells: gen pl, acc pl.
    declension!("indiz", 18, "~", [gender: Neuter], like Tag;
    stem pl: "~ien- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Rindvieh: 17 words (vieh, milchvieh, rindvieh, mastvieh, nutzvieh, krabbelvieh). Like Leuchtkraft, except in 4 cells: nom sg, gen sg, gen pl, acc pl.
    declension!("rindvieh", 17, "~~", [gender: Neuter], like Leuchtkraft;
    stem pl: "~c~er- like lager";
    nom: "~~", _;
    gen_: "~~es", derived;
    acc: _, derived;
    ),
    // Gravis: 17 words (gravis, tenuis, myiasis, acidosis, classis, amanuensis). Like Causa with `i~` after each pattern (`~` after e).
    declension!("gravis", 17, "~i~", like Causa with "i~", "~" after "e";
    ),
    // Quinquagesima: 15 words (quinquagesima, präantepänultima, liquida, muta, pänultima, antepänultima). Like Platte with `a` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("quinquagesima", 15, "~a", [gender: Feminine], like Platte with "a";
    nom: _, "~ä";
    dat: _, "~ä";
    ),
    // Miss: 15 words (kautsch, smartwatch, inbox, bugfix, bitch, deathmatch). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("miss", 15, "~", like Platte;
    stem pl: "~es- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Polio: 14 words (fellatio, ratio, autofellatio, polio, defensio, subdivisio). Like Platte, except in 2 cells: gen pl, acc pl.
    declension!("polio", 14, "~", like Platte;
    stem pl: "~nes- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Schloß: 14 words (schloß, vorhängeschloß, barockschloß, königsschloß, luftschloß, zahlenschloß).
    declension!("schloß", 14, "~oß", [gender: Neuter];
    stem sg: "~o- like guß";
    stem pl: "~össer- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Bailo: 14 words (antipasto, guerrigliero, kyudo, tifoso, fianchetto, stracchino). Like Marend with `` after each pattern (`o` after ~), except in 1 cell: gen sg.
    declension!("bailo", 14, "~o", like Marend with "", "o" after "~";
    gen_: "~o", _;
    ),
    // Apex: 14 words (index, hitzeindex, apex, kodex, verbraucherpreisindex, synthese-index). Like Marend with `z~s` after each pattern (`~x` after ~), except in 1 cell: gen sg.
    declension!("apex", 14, "~~x", [gender: Masculine], like Marend with "z~s", "~x" after "~";
    gen_: "~~x", _;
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
    // Faß: 12 words (faß, weinfaß, pulverfaß, tintenfaß, wasserfaß, holzfaß). Like Ablaß, except in 3 cells: gen pl, acc sg, acc pl.
    declension!("faß", 12, "~aß", [gender: Neuter], like Ablaß;
    stem sg: "~a- like guß";
    stem pl: "~ässer- like lager";
    gen_: _, derived;
    acc: derived, derived;
    ),
    // Genitale: 12 words (generale, korporale, genitale, dimissoriale, adverbiale, insigne). Like Marend with `~n` after each pattern (`~` after ~), except in 1 cell: gen sg.
    declension!("genitale", 12, "~~", [gender: Neuter], like Marend with "~n", "~" after "~";
    gen_: "~~s", _;
    ),
    // Pharmazeutik: 12 words (kosmetik, pharmazeutik, trichobothrium, ostium, subphylum, kislew). Like Rom, except in 1 cell: gen sg.
    declension!("pharmazeutik", 12, "~", like Rom;
    gen_: "~", _;
    ),
    // Vitiligo: 11 words (vitiligo, vertigo, kendo, subordo, infraordo, goshindo). Like Marend with `nes` after each pattern (`o` after ~), except in 1 cell: gen sg.
    declension!("vitiligo", 11, "~o", like Marend with "nes", "o" after "~";
    gen_: "~o", _;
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
    // Gondoliere: 10 words (gondoliere, monsignore, panettone, minestrone, visconte, bersagliere). Like Marend with `` after each pattern (`e` after ~), except in 1 cell: gen sg.
    declension!("gondoliere", 10, "~e", like Marend with "", "e" after "~";
    gen_: "~e", _;
    ),
    // Wettbewerbsvorteil: 10 words (portfolioumschlag, finanzierungsvorgang, anlagehorizont, anlageparameter, anlagezeitraum, portfolioumsatz). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("wettbewerbsvorteil", 10, "~", [gender: Masculine], like Lager;
    stem pl: "~-e- like lager";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Präsens: 9 words (präsens, deponens, definiens, präteritopräsens, präterito-präsens, roborans). Like Platte with `s` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("präsens", 9, "~s", [gender: Neuter], like Platte with "s";
    nom: _, "~tia";
    dat: _, "~tia";
    ),
    // Gravamen: 9 words (wasservolumen, wurzelnomen, notexamen, gravamen, lungenvolumen, juraexamen). Like Marend with `~a` after each pattern (`e~` after ~), except in 1 cell: gen sg.
    declension!("gravamen", 9, "~e~", [gender: Neuter], like Marend with "~a", "e~" after "~";
    gen_: "~e~s", _;
    ),
    // Eisklima: 9 words (tropenklima, weinklima, rebenklima, eisklima, trockenklima, kontinentalklima). Like Vorbau, except in 1 cell: nom pl.
    declension!("eisklima", 9, "~", [gender: Neuter], like Vorbau;
    nom: _, "~te";
    ),
    // Druckbuchstabe: 8 words (kleinbuchstabe, haufe, druckbuchstabe, großdruckbuchstabe, kursivbuchstabe, doppelbuchstabe). Like Platte, except in 1 cell: gen sg.
    declension!("druckbuchstabe", 8, "~", [gender: Masculine], like Platte;
    gen_: "~ns|~n", _;
    ),
    // Zagel: 8 words (gegacker, zagel, gemecker, quargel, röhrenfernseher, anzettel). Like Lager, except in 1 cell: acc sg.
    declension!("zagel", 8, "~", like Lager;
    stem sg: "~- like tag";
    acc: derived, _;
    ),
    // Bocher: 8 words (zaddik, cherub, bocher, pilaw, moschaw, kerub). Like Lager, except in 2 cells: gen pl, acc pl.
    declension!("bocher", 8, "~", like Lager;
    stem pl: "~im- like platte";
    gen_: _, derived;
    acc: _, derived;
    ),
    // Numerale: 8 words (kardinale, ordinale, numerale, pronominale, antifebrile, quale). Like Marend with `a` after each pattern (`e` after ~), except in 1 cell: gen sg.
    declension!("numerale", 8, "~e", [gender: Neuter], like Marend with "a", "e" after "~";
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
    // Fiduz: 8 words (pferdefuhrwerk, fiduz, baustil, kornkreis, garbenbund, pferdewirt). Like Tag, except in 1 cell: dat sg.
    declension!("fiduz", 8, "~", like Tag;
    dat: "~e", _;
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
    // Kappes: 7 words (kappes, fuppes, nippes, varietas, regens, herpes). Like Platte with `~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("kappes", 7, "~~", like Platte with "~";
    nom: _, "~te~";
    dat: _, "~te~";
    ),
    // Helix: 7 words (helix, vox, unix, volvox, obstetrix, dux). Like Platte with `x` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("helix", 7, "~x", like Platte with "x";
    nom: _, "~ces";
    dat: _, "~ces";
    ),
    // Yeoman: 7 words (stuntman, atman, yeoman, selfmademan, heman, anchorwoman). Like Causa with `a~` after each pattern (`~` after e).
    declension!("yeoman", 7, "~a~", like Causa with "a~", "~" after "e";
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
    // Dressman: 6 words (anchorman, gentleman, dressman, dutchman, gunman, freshman). Like Causa with `~` after each pattern (`a~` after ~), except in 1 cell: gen sg.
    declension!("dressman", 6, "~a~", [gender: Masculine], like Causa with "~", "a~" after "~";
    gen_: "~a~s", _;
    ),
    // Mehrzweck: 6 words (verdachtsmoment, häufungspunkt, mehrzweck, nierenfett, erkrankungsbeginn, tragegefühl). Like Tag, except in 1 cell: dat pl.
    declension!("mehrzweck", 6, "~", like Tag;
    dat: _, "~e";
    ),
    // Frauenherz: 6 words (artischockenherz, menschenherz, frauenherz, pferdeherz, scheißherz, riesenherz). Like Minderung, except in 1 cell: gen sg.
    declension!("frauenherz", 6, "~", [gender: Neuter], like Minderung;
    gen_: "~ens|~es", _;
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
    // Korpus: 5 words (tempus, korpus, sprachkorpus, corpus, textkorpus). Like Platte with `us` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("korpus", 5, "~us", [gender: Neuter], like Platte with "us";
    nom: _, "~ora";
    dat: _, "~ora";
    ),
    // Glottis: 5 words (glottis, klitoris, glans, capsulitis, conjunctivitis). Like Platte with `~` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("glottis", 5, "~~", [gender: Feminine], like Platte with "~";
    nom: _, "~de~";
    dat: _, "~de~";
    ),
    // Hook: 5 words (koog, hook, schooß, schoos, schooss). Like Korb, except in 1 cell: acc sg.
    declension!("hook", 5, "~oo~", [gender: Masculine], like Korb;
    stem sg: "~oo~- like eis";
    acc: derived, _;
    ),
    // Marend: 5 words (marend, pelmen, somal, signor, silowik). Like Kokos, except in 1 cell: nom sg.
    declension!("marend", 5, "~", like Kokos;
    nom: "~", _;
    ),
    // Straß: 5 words (verdammniß, verdamniß, straß, profeß, erkenntniß). Like Action with `ß` after each pattern (`se` after s), except in 1 cell: dat pl.
    declension!("straß", 5, "~ß", like Action with "ß", "se" after "s";
    dat: _, "~ssen";
    ),
    // Zane: 5 words (condottiere, kondottiere, bacile, zanne, zane). Like Marend with `` after each pattern (`e` after ~), except in 1 cell: gen sg.
    declension!("zane", 5, "~e", like Marend with "", "e" after "~";
    gen_: "~es", _;
    ),
    // Griwna: 5 words (isba, stotinka, papirossa, naliwka, griwna). Like Marend with `` after each pattern (`a` after ~), except in 1 cell: gen sg.
    declension!("griwna", 5, "~a", [gender: Feminine], like Marend with "", "a" after "~";
    gen_: "~a", _;
    ),
    // Heros: 5 words (heros, epistaxis, taxis, topotaxis, kulturheros). Like Minderung with `` after each pattern (`s` after ~).
    declension!("heros", 5, "~s", like Minderung with "", "s" after "~";
    ),
    // Graduale: 5 words (pontifikale, graduale, internationale, zeremoniale, rationale). Like Marend with `~n` after each pattern (`~` after ~), except in 1 cell: gen sg.
    declension!("graduale", 5, "~~", like Marend with "~n", "~" after "~";
    gen_: "~~", _;
    ),
    // Apfel: 4 words (apfel, appel, acker, aiw). Like Platte, except in 4 cells: nom sg, nom pl, gen sg, dat pl.
    declension!("apfel", 4, "a~", [gender: Masculine], like Platte;
    nom: "a~", "ä~";
    gen_: "a~s", _;
    dat: _, "ä~n";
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
    // Kipppunkt: 4 words (liebesakt, kipppunkt, kippunkt, kipp-punkt). Like Tag, except in 1 cell: gen sg.
    declension!("kipppunkt", 4, "~", [gender: Masculine], like Tag;
    gen_: "~e|~es", _;
    ),
    // Freie: 4 words (freie, harmonische, aranese, sinnesphysiologe). Like Hausgenosse, except in 1 cell: acc sg.
    declension!("freie", 4, "~", like Hausgenosse;
    acc: derived, _;
    ),
    // Slash: 4 words (slash, spielekanon, fächerkanon, wertekanon). Like Lager, except in 3 cells: nom pl, gen pl, dat pl.
    declension!("slash", 4, "~", [gender: Masculine], like Lager;
    nom: _, "~s|~es";
    gen_: _, "~es|~s";
    dat: _, "~s|~es";
    ),
    // Emissionsverb: 4 words (emissionsverb, visegrád-staat, eu-staat, gus-staat). Like Ohr, except in 1 cell: dat sg.
    declension!("emissionsverb", 4, "~", like Ohr;
    dat: "~e|~", _;
    ),
    // Fluor: 4 words (fluor, tremor, liquor, pikador). Like Miss, except in 2 cells: dat sg, acc sg.
    declension!("fluor", 4, "~", like Miss;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
    ),
    // Kaktus: 4 words (kaktus, duktus, feigenkaktus, blattkaktus). Like Chauvinismus, except in 3 cells: nom pl, gen sg, dat pl.
    declension!("kaktus", 4, "~us", [gender: Masculine], like Chauvinismus;
    nom: _, "~een|~usse";
    gen_: "~us|~usses", _;
    dat: _, "~een|~ussen";
    ),
    // Bettcouch: 4 words (bettcouch, anch, couchpotato, viehranch). Like Slash, except in 1 cell: gen sg.
    declension!("bettcouch", 4, "~", like Slash;
    gen_: "~", _;
    ),
    // Embryo: 3 words (embryo, gayo, zenturio). Like Hündin, except in 2 cells: dat sg, acc sg.
    declension!("embryo", 3, "~", like Hündin;
    stem sg: "~- like lager";
    dat: derived, _;
    acc: derived, _;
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
    // Codex: 3 words (codex, pollex, vertex). Like Marend with `c~s` after each pattern (`~x` after ~), except in 1 cell: gen sg.
    declension!("codex", 3, "~~x", [gender: Masculine], like Marend with "c~s", "~x" after "~";
    gen_: "~~x", _;
    ),
    // Vigil: 3 words (vigil, epithel, antezedenz). Like Spielmaterial, except in 1 cell: gen sg.
    declension!("vigil", 3, "~", like Spielmaterial;
    gen_: "~", _;
    ),
    // Pharynx: 3 words (pharynx, quinkunx, salpinx). Like Platte with `x` after each pattern, except in 2 cells: nom pl, dat pl.
    declension!("pharynx", 3, "~x", like Platte with "x";
    nom: _, "~gen";
    dat: _, "~gen";
    ),
    // Profoss: 3 words (steinmetz, sauhirt, profoss). Like Pilot, except in 1 cell: nom pl.
    declension!("profoss", 3, "~", [gender: Masculine], like Pilot;
    nom: _, "~e|~en";
    ),
    // Tory: 3 words (tupperparty, tory, brony). Like Marend with `es` after each pattern (`y` after ~), except in 1 cell: gen sg.
    declension!("tory", 3, "~y", like Marend with "es", "y" after "~";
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
    // Kalfaterer: 3 words (sicherheitsroboter, kalfaterer, kampfroboter). Like Lager, except in 1 cell: acc sg.
    declension!("kalfaterer", 3, "~", [gender: Masculine], like Lager;
    acc: "~n", _;
    ),
    // Narrenattribut: 3 words (narrenattribut, südafrikaurlaub, fischerei-verein). Like Tag, except in 2 cells: dat sg, acc pl.
    declension!("narrenattribut", 3, "~", like Tag;
    dat: derived, _;
    acc: _, "~";
    ),
    // Modus: 2 words (fundus, spundus). Like Marend with `` after each pattern (`us` after ~), except in 1 cell: gen sg.
    declension!("modus", 2, "~us", like Marend with "", "us" after "~";
    gen_: "~us", _;
    ),
];
