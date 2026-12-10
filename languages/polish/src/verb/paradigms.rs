//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~aćˇ`, `googlować`: the stem and `aćˇ`). A stem in two pieces (`~o~ić`, `postanowić`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a conjugation whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~aćˇ`: `googlować`).

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem non_past_1_sg: \"~- like googlować\"`: the slot's cells are `googlować`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `infinitive`
/// `non_past_1` (sg, pl)
/// `non_past_2` (sg, pl)
/// `non_past_3` (sg, pl)
/// `past_1` (m, f, n, vir, nvir)
/// `past_2` (m, f, n, vir, nvir)
/// `past_3` (m, f, n, vir, nvir)
/// `conditional_1` (m, f, n, vir, nvir)
/// `conditional_2` (m, f, n, vir, nvir)
/// `conditional_3` (m, f, n, vir, nvir)
/// `imperative_1` (sg, pl)
/// `imperative_2` (sg, pl)
/// `imperative_3` (sg, pl)
/// `impersonal`
/// `participle` (act, pass)
/// `adverbial_participle` (contemp, ant)
/// `verbal_noun`
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem infinitive: $s0:tt;)?
     $(stem non_past_1_sg: $s1:tt;)?
     $(stem past_1_m: $s2:tt;)?
     $(stem past_1_f: $s3:tt;)?
     $(stem vir: $s4:tt;)?
     $(stem impersonal: $s5:tt;)?
     $(infinitive: $c0:tt;)?
     $(non_past_1: $c1:tt, $c2:tt;)?
     $(non_past_2: $c3:tt, $c4:tt;)?
     $(non_past_3: $c5:tt, $c6:tt;)?
     $(past_1: $c7:tt, $c8:tt, $c9:tt, $c10:tt, $c11:tt;)?
     $(past_2: $c12:tt, $c13:tt, $c14:tt, $c15:tt, $c16:tt;)?
     $(past_3: $c17:tt, $c18:tt, $c19:tt, $c20:tt, $c21:tt;)?
     $(conditional_1: $c22:tt, $c23:tt, $c24:tt, $c25:tt, $c26:tt;)?
     $(conditional_2: $c27:tt, $c28:tt, $c29:tt, $c30:tt, $c31:tt;)?
     $(conditional_3: $c32:tt, $c33:tt, $c34:tt, $c35:tt, $c36:tt;)?
     $(imperative_1: $c37:tt, $c38:tt;)?
     $(imperative_2: $c39:tt, $c40:tt;)?
     $(imperative_3: $c41:tt, $c42:tt;)?
     $(impersonal: $c43:tt;)?
     $(participle: $c44:tt, $c45:tt;)?
     $(adverbial_participle: $c46:tt, $c47:tt;)?
     $(verbal_noun: $c48:tt;)?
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
                $(flexion::cell!($c48),)? "\t",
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

/// An inherent feature's value, as `(feature, value)` by their places.
macro_rules! feature {
    (aspect: $v:ident) => {
        (0, crate::Aspect::$v as u8)
    };
}

/// Every conjugation learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Conjugation {
    /// Like `googlować`: 3,083 words.
    Googlować,
    /// Like `trzymać`: 3,070 words.
    Trzymać,
    /// Like `baczyć`: 717 words.
    Baczyć,
    /// Like `postawić`: 408 words.
    Postawić,
    /// Like `ogarnąć`: 376 words.
    Ogarnąć,
    /// Like `zwolnić`: 324 words.
    Zwolnić,
    /// Like `czesać`: 266 words.
    Czesać,
    /// Like `strzelić`: 244 words.
    Strzelić,
    /// Like `wychodzić`: 221 words.
    Wychodzić,
    /// Like `rzucić`: 208 words.
    Rzucić,
    /// Like `poszaleć`: 192 words.
    Poszaleć,
    /// Like `delikatnieć`: 171 words.
    Delikatnieć,
    /// Like `bić`: 159 words.
    Bić,
    /// Like `złapać`: 147 words.
    Złapać,
    /// Like `nosić`: 107 words.
    Nosić,
    /// Like `leżeć`: 88 words.
    Leżeć,
    /// Like `zakwitnąć`: 87 words.
    Zakwitnąć,
    /// Like `zlać`: 69 words.
    Zlać,
    /// Like `czyścić`: 69 words.
    Czyścić,
    /// Like `podawać`: 57 words.
    Podawać,
    /// Like `przewinąć`: 56 words.
    Przewinąć,
    /// Like `broić`: 50 words.
    Broić,
    /// Like `postanowić`: 49 words.
    Postanowić,
    /// Like `cisnąć`: 48 words.
    Cisnąć,
    /// Like `kazić`: 47 words.
    Kazić,
    /// Like `przetrzeć`: 42 words.
    Przetrzeć,
    /// Like `założyć`: 37 words.
    Założyć,
    /// Like `lodowacieć`: 36 words.
    Lodowacieć,
    /// Like `ugodzić`: 34 words.
    Ugodzić,
    /// Like `piec`: 33 words.
    Piec,
    /// Like `kleić`: 31 words.
    Kleić,
    /// Like `pleść`: 31 words.
    Pleść,
    /// Like `rwać`: 29 words.
    Rwać,
    /// Like `naświetlić`: 27 words.
    Naświetlić,
    /// Like `zająć`: 24 words.
    Zająć,
    /// Like `zbiec`: 24 words.
    Zbiec,
    /// Like `okazać`: 22 words.
    Okazać,
    /// Like `zabrać`: 20 words.
    Zabrać,
    /// Like `podać`: 20 words.
    Podać,
    /// Like `dostać`: 20 words.
    Dostać,
    /// Like `zajrzeć`: 19 words.
    Zajrzeć,
    /// Like `lecieć`: 19 words.
    Lecieć,
    /// Like `zajmować`: 18 words.
    Zajmować,
    /// Like `widzieć`: 18 words.
    Widzieć,
    /// Like `bronić`: 17 words.
    Bronić,
    /// Like `wymodlić`: 17 words.
    Wymodlić,
    /// Like `garnąć`: 17 words.
    Garnąć,
    /// Like `cierpieć`: 16 words.
    Cierpieć,
    /// Like `rozetrzeć`: 16 words.
    Rozetrzeć,
    /// Like `piąć`: 16 words.
    Piąć,
    /// Like `łajać`: 16 words.
    Łajać,
    /// Like `jechać`: 15 words.
    Jechać,
    /// Like `robić`: 15 words.
    Robić,
    /// Like `dowieźć`: 15 words.
    Dowieźć,
    /// Like `odbyć`: 15 words.
    Odbyć,
    /// Like `zleźć`: 15 words.
    Zleźć,
    /// Like `zapaść`: 15 words.
    Zapaść,
    /// Like `dowozić`: 15 words.
    Dowozić,
    /// Like `wyrosnąć`: 14 words.
    Wyrosnąć,
    /// Like `przynieść`: 14 words.
    Przynieść,
    /// Like `opowiedzieć`: 13 words.
    Opowiedzieć,
    /// Like `siąść`: 13 words.
    Siąść,
    /// Like `gnieździć`: 13 words.
    Gnieździć,
    /// Like `zacząć`: 12 words.
    Zacząć,
    /// Like `obesłać`: 12 words.
    Obesłać,
    /// Like `przywlec`: 12 words.
    Przywlec,
    /// Like `gryźć`: 12 words.
    Gryźć,
    /// Like `jeść`: 11 words.
    Jeść,
    /// Like `mdlić`: 11 words.
    Mdlić,
    /// Like `spłukać`: 10 words.
    Spłukać,
    /// Like `darzyć`: 10 words.
    Darzyć,
    /// Like `kraść`: 10 words.
    Kraść,
    /// Like `wywieść`: 10 words.
    Wywieść,
    /// Like `przeżreć`: 10 words.
    Przeżreć,
    /// Like `móc`: 9 words.
    Móc,
    /// Like `dojść`: 9 words.
    Dojść,
    /// Like `wpiąć`: 9 words.
    Wpiąć,
    /// Like `naciąć`: 9 words.
    Naciąć,
    /// Like `rozumieć`: 9 words.
    Rozumieć,
    /// Like `kłaść`: 9 words.
    Kłaść,
    /// Like `wygasnąć`: 9 words.
    Wygasnąć,
    /// Like `zwiędnąć`: 9 words.
    Zwiędnąć,
    /// Like `strzyc`: 7 words.
    Strzyc,
    /// Like `przespać`: 7 words.
    Przespać,
    /// Like `wejść`: 6 words.
    Wejść,
    /// Like `zapomnieć`: 6 words.
    Zapomnieć,
    /// Like `odebrać`: 6 words.
    Odebrać,
    /// Like `maznąć`: 6 words.
    Maznąć,
    /// Like `uciec`: 6 words.
    Uciec,
    /// Like `obciąć`: 6 words.
    Obciąć,
    /// Like `rozstrzeliwać`: 6 words.
    Rozstrzeliwać,
    /// Like `podjąć`: 5 words.
    Podjąć,
    /// Like `osłonić`: 5 words.
    Osłonić,
    /// Like `wyprząc`: 5 words.
    Wyprząc,
    /// Like `upamiętnić`: 5 words.
    Upamiętnić,
    /// Like `urzec`: 5 words.
    Urzec,
    /// Like `ląc`: 5 words.
    Ląc,
    /// Like `chrzcić`: 4 words.
    Chrzcić,
    /// Like `uwziąć`: 4 words.
    Uwziąć,
    /// Like `doprząść`: 4 words.
    Doprząść,
    /// Like `blednąć`: 4 words.
    Blednąć,
    /// Like `bać`: 3 words.
    Bać,
    /// Like `boleć`: 3 words.
    Boleć,
    /// Like `mleć`: 3 words.
    Mleć,
    /// Like `gwizdać`: 3 words.
    Gwizdać,
    /// Like `wykaszleć`: 3 words.
    Wykaszleć,
    /// Like `bździć`: 3 words.
    Bździć,
    /// Like `mścić`: 3 words.
    Mścić,
    /// Like `dnieć`: 3 words.
    Dnieć,
    /// Like `roztrząść`: 3 words.
    Roztrząść,
    /// Like `więzić`: 3 words.
    Więzić,
    /// Like `upomnieć`: 3 words.
    Upomnieć,
    /// Like `druzgotać`: 3 words.
    Druzgotać,
    /// Like `obeschnąć`: 3 words.
    Obeschnąć,
    /// Like `odchwaścić`: 3 words.
    Odchwaścić,
    /// Like `wyłgać`: 3 words.
    Wyłgać,
    /// Like `winien`: 1 word.
    Winien,
    /// Like `brzdękać`: 1 word.
    Brzdękać,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 118] = [
        Conjugation::Googlować,
        Conjugation::Trzymać,
        Conjugation::Baczyć,
        Conjugation::Postawić,
        Conjugation::Ogarnąć,
        Conjugation::Zwolnić,
        Conjugation::Czesać,
        Conjugation::Strzelić,
        Conjugation::Wychodzić,
        Conjugation::Rzucić,
        Conjugation::Poszaleć,
        Conjugation::Delikatnieć,
        Conjugation::Bić,
        Conjugation::Złapać,
        Conjugation::Nosić,
        Conjugation::Leżeć,
        Conjugation::Zakwitnąć,
        Conjugation::Zlać,
        Conjugation::Czyścić,
        Conjugation::Podawać,
        Conjugation::Przewinąć,
        Conjugation::Broić,
        Conjugation::Postanowić,
        Conjugation::Cisnąć,
        Conjugation::Kazić,
        Conjugation::Przetrzeć,
        Conjugation::Założyć,
        Conjugation::Lodowacieć,
        Conjugation::Ugodzić,
        Conjugation::Piec,
        Conjugation::Kleić,
        Conjugation::Pleść,
        Conjugation::Rwać,
        Conjugation::Naświetlić,
        Conjugation::Zająć,
        Conjugation::Zbiec,
        Conjugation::Okazać,
        Conjugation::Zabrać,
        Conjugation::Podać,
        Conjugation::Dostać,
        Conjugation::Zajrzeć,
        Conjugation::Lecieć,
        Conjugation::Zajmować,
        Conjugation::Widzieć,
        Conjugation::Bronić,
        Conjugation::Wymodlić,
        Conjugation::Garnąć,
        Conjugation::Cierpieć,
        Conjugation::Rozetrzeć,
        Conjugation::Piąć,
        Conjugation::Łajać,
        Conjugation::Jechać,
        Conjugation::Robić,
        Conjugation::Dowieźć,
        Conjugation::Odbyć,
        Conjugation::Zleźć,
        Conjugation::Zapaść,
        Conjugation::Dowozić,
        Conjugation::Wyrosnąć,
        Conjugation::Przynieść,
        Conjugation::Opowiedzieć,
        Conjugation::Siąść,
        Conjugation::Gnieździć,
        Conjugation::Zacząć,
        Conjugation::Obesłać,
        Conjugation::Przywlec,
        Conjugation::Gryźć,
        Conjugation::Jeść,
        Conjugation::Mdlić,
        Conjugation::Spłukać,
        Conjugation::Darzyć,
        Conjugation::Kraść,
        Conjugation::Wywieść,
        Conjugation::Przeżreć,
        Conjugation::Móc,
        Conjugation::Dojść,
        Conjugation::Wpiąć,
        Conjugation::Naciąć,
        Conjugation::Rozumieć,
        Conjugation::Kłaść,
        Conjugation::Wygasnąć,
        Conjugation::Zwiędnąć,
        Conjugation::Strzyc,
        Conjugation::Przespać,
        Conjugation::Wejść,
        Conjugation::Zapomnieć,
        Conjugation::Odebrać,
        Conjugation::Maznąć,
        Conjugation::Uciec,
        Conjugation::Obciąć,
        Conjugation::Rozstrzeliwać,
        Conjugation::Podjąć,
        Conjugation::Osłonić,
        Conjugation::Wyprząc,
        Conjugation::Upamiętnić,
        Conjugation::Urzec,
        Conjugation::Ląc,
        Conjugation::Chrzcić,
        Conjugation::Uwziąć,
        Conjugation::Doprząść,
        Conjugation::Blednąć,
        Conjugation::Bać,
        Conjugation::Boleć,
        Conjugation::Mleć,
        Conjugation::Gwizdać,
        Conjugation::Wykaszleć,
        Conjugation::Bździć,
        Conjugation::Mścić,
        Conjugation::Dnieć,
        Conjugation::Roztrząść,
        Conjugation::Więzić,
        Conjugation::Upomnieć,
        Conjugation::Druzgotać,
        Conjugation::Obeschnąć,
        Conjugation::Odchwaścić,
        Conjugation::Wyłgać,
        Conjugation::Winien,
        Conjugation::Brzdękać,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 118] = [
    // Googlować: 3,083 words (googlować, mulczować, potrzebować, znajdować, notować, wymiotować).
    conjugation!("googlować", 3083, "~aćˇ";
    stem non_past_1_sg: "~- like googlować";
    stem past_1_m: "~a- like googlować";
    infinitive: "~aćˇ";
    past_1: _, "~ałamˇ", _, "~aliśmyˇ", _;
    impersonal: "~anoˇ";
    participle: _, "~anyˇ";
    verbal_noun: "~anieˇ";
    ),
    // Trzymać: 3,070 words (wymagać, śpiewać, guglać, czekać, rozbierać, posiadać). Like Googlować, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("trzymać", 3070, "~ć", like Googlować;
    stem non_past_1_sg: "~- like trzymać";
    stem past_1_m: "~- like trzymać";
    stem impersonal: "~n- like trzymać";
    infinitive: "~ć";
    past_1: _, "~łam", _, "~liśmy", _;
    ),
    // Baczyć: 717 words (pieprzyć, ćwiczyć, uczyć, łączyć, wyznaczyć, wietrzyć). Like Googlować, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("baczyć", 717, "~yć", like Googlować;
    stem non_past_1_sg: "~- like baczyć";
    stem past_1_m: "~y- like trzymać";
    stem impersonal: "~- like baczyć";
    infinitive: "~yć";
    past_1: _, "~yłam", _, "~yliśmy", _;
    ),
    // Postawić: 408 words (lubić, kupić, wątpić, karmić, dymić, szczepić). Like Baczyć, except in 6 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir.
    conjugation!("postawić", 408, "~ić", like Baczyć;
    stem past_1_m: "~i- like trzymać";
    stem impersonal: "~i- like baczyć";
    infinitive: "~ić";
    non_past_1: "~ię", "~imy";
    non_past_3: _, "~ią";
    past_1: _, "~iłam", _, "~iliśmy", _;
    ),
    // Ogarnąć: 376 words (połknąć, kliknąć, zamknąć, ściągnąć, zniknąć, sprzątnąć). Like Baczyć, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("ogarnąć", 376, "~ąć", [aspect: Perfective], like Baczyć;
    stem non_past_1_sg: "~- like ogarnąć";
    stem past_1_m: "~ą- like trzymać";
    stem impersonal: "~ię- like ogarnąć";
    infinitive: "~ąć";
    past_1: _, "~ęłam", _, "~ęliśmy", _;
    ),
    // Zwolnić: 324 words (dzwonić, potrafić, zadzwonić, zmienić, winić, ranić). Like Trzymać, except in 2 cells: non_past_1 sg, non_past_3 pl.
    conjugation!("zwolnić", 324, "~ć", like Trzymać;
    stem impersonal: "~- like baczyć";
    non_past_1: "~ę", _;
    non_past_3: _, "~ą";
    ),
    // Czesać: 266 words (pisać, wytryskiwać, karać, czesać, wycofywać, piać). Like Googlować, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("czesać", 266, "~ać", like Googlować;
    stem non_past_1_sg: "~z- like czesać";
    stem past_1_m: "~a- like trzymać";
    stem impersonal: "~an- like trzymać";
    infinitive: "~ać";
    past_1: _, "~ałam", _, "~aliśmy", _;
    ),
    // Strzelić: 244 words (dzielić, pierdolić, mylić, palić, wymyślić, zapalić). Like Postawić, except in 2 cells: non_past_1 sg, non_past_3 pl.
    conjugation!("strzelić", 244, "~ić", like Postawić;
    stem impersonal: "~- like baczyć";
    non_past_1: "~ę", _;
    non_past_3: _, "~ą";
    ),
    // Wychodzić: 221 words (szkodzić, prowadzić, poprowadzić, zaprowadzić, przewodzić, wychodzić). Like Czesać, except in 5 cells: infinitive, non_past_1 pl, past_1 f, past_1 vir, imperative_1 pl.
    conjugation!("wychodzić", 221, "~zić", like Czesać;
    stem past_1_m: "~zi- like trzymać";
    stem impersonal: "~z- like baczyć";
    infinitive: "~zić";
    non_past_1: _, "~zimy";
    past_1: _, "~ziłam", _, "~ziliśmy", _;
    imperative_1: _, "~źmy";
    ),
    // Rzucić: 208 words (skręcić, płacić, pocić, tracić, kręcić, gwałcić). Like Googlować, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("rzucić", 208, "~cić", like Googlować;
    stem past_1_m: "~ci- like trzymać";
    stem impersonal: "~c- like baczyć";
    infinitive: "~cić";
    non_past_1: "~cę", "~cimy";
    non_past_3: _, "~cą";
    past_1: _, "~ciłam", _, "~ciliśmy", _;
    imperative_1: _, "~ćmy";
    ),
    // Poszaleć: 192 words (mieć, ocipieć, zmądrzeć, stwardnieć, oszaleć, stopnieć). Like Czesać, except in 3 cells: infinitive, past_1 vir, verbal_noun.
    conjugation!("poszaleć", 192, "~eć", [aspect: Perfective], like Czesać;
    stem non_past_1_sg: "~ej- like czesać";
    infinitive: "~eć";
    past_1: _, _, _, "~eliśmy", _;
    verbal_noun: "~enie";
    ),
    // Delikatnieć: 171 words (starzeć, istnieć, linieć, szaleć, wonieć, gorzeć). Like Poszaleć, except in 2 cells: participle pass, adverbial_participle ant.
    conjugation!("delikatnieć", 171, "~eć", [aspect: Imperfective], like Poszaleć;
    participle: _, derived;
    adverbial_participle: _, derived;
    ),
    // Bić: 159 words (pić, żyć, myć, przeżyć, truć, otruć). Like Trzymać.
    conjugation!("bić", 159, "~ć", like Trzymać;
    stem non_past_1_sg: "~j- like czesać";
    stem impersonal: "~- like ogarnąć";
    ),
    // Złapać: 147 words (sypać, złamać, kopać, kłamać, jebać, chrapać). Like Czesać, except in 4 cells: non_past_1 sg, non_past_1 pl, non_past_3 pl, imperative_1 pl.
    conjugation!("złapać", 147, "~ać", like Czesać;
    non_past_1: "~ię", "~iemy";
    non_past_3: _, "~ią";
    imperative_1: _, "~my";
    ),
    // Nosić: 107 words (prosić, gasić, nosić, podnosić, poprosić, przeprosić). Like Googlować, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("nosić", 107, "~sić", like Googlować;
    stem past_1_m: "~si- like trzymać";
    stem impersonal: "~sz- like baczyć";
    infinitive: "~sić";
    non_past_1: "~szę", "~simy";
    non_past_3: _, "~szą";
    past_1: _, "~siłam", _, "~siliśmy", _;
    imperative_1: _, "~śmy";
    ),
    // Leżeć: 88 words (słyszeć, musieć, myśleć, należeć, patrzeć, leżeć). Like Poszaleć.
    conjugation!("leżeć", 88, "~eć", like Poszaleć;
    stem non_past_1_sg: "~- like baczyć";
    ),
    // Zakwitnąć: 87 words (pęknąć, chudnąć, marznąć, zdechnąć, schnąć, obrzęknąć). Like Trzymać, except in 1 cell: infinitive.
    conjugation!("zakwitnąć", 87, "~nąć", like Trzymać;
    stem non_past_1_sg: "~n- like ogarnąć";
    stem past_1_m: "~ł- like zakwitnąć";
    stem impersonal: "~nię- like ogarnąć";
    infinitive: "~nąć";
    ),
    // Zlać: 69 words (wylać, olać, podlać, zalać, podgrzać, rozlać). Like Poszaleć, except in 2 cells: infinitive, past_1 vir.
    conjugation!("zlać", 69, "~ać", [aspect: Perfective], like Poszaleć;
    stem impersonal: "~an- like trzymać";
    infinitive: "~ać";
    past_1: _, _, _, "~aliśmy", _;
    ),
    // Czyścić: 69 words (czyścić, upuścić, zazdrościć, przypuścić, puścić, opuścić). Like Googlować, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("czyścić", 69, "~ścić", like Googlować;
    stem past_1_m: "~ści- like trzymać";
    stem impersonal: "~szcz- like baczyć";
    infinitive: "~ścić";
    non_past_1: "~szczę", "~ścimy";
    non_past_3: _, "~szczą";
    past_1: _, "~ściłam", _, "~ściliśmy", _;
    imperative_1: _, "~śćmy";
    ),
    // Podawać: 57 words (dawać, dodawać, wstawać, sprzedawać, zostawać, poznawać). Like Bić, except in 5 cells: infinitive, past_1 f, past_1 vir, imperative_1 pl, adverbial_participle ant.
    conjugation!("podawać", 57, "~wać", [aspect: Imperfective], like Bić;
    stem past_1_m: "~wał- like delikatnieć";
    stem impersonal: "~wan- like trzymać";
    infinitive: "~wać";
    past_1: _, "~wałam", _, "~waliśmy", _;
    imperative_1: _, "~wajmy";
    adverbial_participle: _, derived;
    ),
    // Przewinąć: 56 words (płynąć, usunąć, pragnąć, tonąć, płonąć, ginąć). Like Zakwitnąć, except in 3 cells: past_1 f, past_1 vir, imperative_1 pl.
    conjugation!("przewinąć", 56, "~nąć", like Zakwitnąć;
    stem past_1_m: "~ną- like trzymać";
    past_1: _, "~nęłam", _, "~nęliśmy", _;
    imperative_1: _, "~ńmy";
    ),
    // Broić: 50 words (poić, doić, koić, kroić, stroić, goić). Like Googlować, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("broić", 50, "~oić", like Googlować;
    stem non_past_1_sg: "~- like broić";
    stem past_1_m: "~oi- like trzymać";
    stem impersonal: "~oj- like baczyć";
    infinitive: "~oić";
    past_1: _, "~oiłam", _, "~oiliśmy", _;
    ),
    // Postanowić: 49 words (zrobić, nadrobić, podrobić, uzmysłowić, przyozdobić, postanowić).
    conjugation!("postanowić", 49, "~o~ić", [aspect: Perfective];
    stem past_1_m: "~o~i- like trzymać";
    stem impersonal: "~o~i- like baczyć";
    infinitive: "~o~ić";
    non_past_1: "~o~ię", "~o~imy";
    non_past_3: _, "~o~ią";
    past_1: _, "~o~iłam", _, "~o~iliśmy", _;
    imperative_1: _, "~ó~my";
    ),
    // Cisnąć: 48 words (zasnąć, kisnąć, gasnąć, musnąć, ścisnąć, przycisnąć). Like Postanowić, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("cisnąć", 48, "~s~ąć", [aspect: Perfective], like Postanowić;
    stem past_1_m: "~s~ą- like trzymać";
    stem impersonal: "~ś~ię- like ogarnąć";
    infinitive: "~s~ąć";
    non_past_1: "~s~ę", "~ś~iemy";
    non_past_3: _, "~s~ą";
    past_1: _, "~s~ęłam", _, "~s~ęliśmy", _;
    imperative_1: _, "~ś~ijmy";
    ),
    // Kazić: 47 words (obrazić, grozić, razić, mrozić, łazić, mierzić). Like Wychodzić, except in 2 cells: non_past_1 sg, non_past_3 pl.
    conjugation!("kazić", 47, "~zić", like Wychodzić;
    stem impersonal: "~ż- like baczyć";
    non_past_1: "~żę", _;
    non_past_3: _, "~żą";
    ),
    // Przetrzeć: 42 words (umrzeć, drzeć, przeć, zawrzeć, trzeć, mrzeć). Like Postanowić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("przetrzeć", 42, "~~zeć", like Postanowić;
    stem non_past_1_sg: "~~- like przetrzeć";
    stem past_1_m: "~a~ł- like zakwitnąć";
    stem impersonal: "~a~- like ogarnąć";
    infinitive: "~~zeć";
    past_1: _, "~a~łam", _, "~a~liśmy", _;
    ),
    // Założyć: 37 words (tworzyć, otworzyć, cudzołożyć, łożyć, założyć, morzyć). Like Postanowić, except in 6 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir.
    conjugation!("założyć", 37, "~o~yć", like Postanowić;
    stem past_1_m: "~o~y- like trzymać";
    stem impersonal: "~o~- like baczyć";
    infinitive: "~o~yć";
    non_past_1: "~o~ę", "~o~ymy";
    non_past_3: _, "~o~ą";
    past_1: _, "~o~yłam", _, "~o~yliśmy", _;
    ),
    // Lodowacieć: 36 words (śniedzieć, zaśniedzieć, lodowacieć, zlodowacieć, hardzieć, żydzieć). Like Postanowić, except in 6 cells: infinitive, past_1 f, past_1 vir, impersonal, participle pass, verbal_noun.
    conjugation!("lodowacieć", 36, "~~eć", like Postanowić;
    stem non_past_1_sg: "~~ej- like czesać";
    stem past_1_m: "~~a- like trzymać";
    infinitive: "~~eć";
    past_1: _, "~~ałam", _, "~~eliśmy", _;
    impersonal: "~~ano";
    participle: _, derived;
    verbal_noun: "~en~e";
    ),
    // Ugodzić: 34 words (dowodzić, urodzić, rodzić, wodzić, grodzić, słodzić). Like Postanowić, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("ugodzić", 34, "~o~zić", like Postanowić;
    stem past_1_m: "~o~zi- like trzymać";
    stem impersonal: "~o~z- like baczyć";
    infinitive: "~o~zić";
    non_past_1: "~o~zę", "~o~zimy";
    non_past_3: _, "~o~zą";
    past_1: _, "~o~ziłam", _, "~o~ziliśmy", _;
    imperative_1: _, "~ó~źmy";
    ),
    // Piec: 33 words (piec, rzec, siec, tłuc, ciec, strzyc). Like Googlować, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("piec", 33, "~c", like Googlować;
    stem past_1_m: "~kł- like zakwitnąć";
    stem impersonal: "~cz- like baczyć";
    infinitive: "~c";
    non_past_1: "~kę", "~czemy";
    non_past_3: _, "~ką";
    past_1: _, "~kłam", _, "~kliśmy", _;
    imperative_1: _, "~czmy";
    ),
    // Kleić: 31 words (kleić, czaić, taić, wykoleić, przyzwyczaić, wkleić). Like Postawić, except in 3 cells: non_past_1 sg, non_past_3 pl, imperative_1 pl.
    conjugation!("kleić", 31, "~ić", like Postawić;
    stem impersonal: "~j- like baczyć";
    non_past_1: "~ję", _;
    non_past_3: _, "~ją";
    imperative_1: _, "~jmy";
    ),
    // Pleść: 31 words (gnieść, pleść, mieść, wymieść, przepleść, spleść). Like Googlować, except in 11 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 m, past_1 f, ….
    conjugation!("pleść", 31, "~eść", like Googlować;
    stem impersonal: "~ec- like pleść";
    infinitive: "~eść";
    non_past_1: "~otę", "~eciemy";
    non_past_3: _, "~otą";
    past_1: "~otłem", "~otłam", _, "~etliśmy", _;
    past_2: "~otłeś", _, _, _, _;
    past_3: "~ótł", _, _, _, _;
    imperative_1: _, "~ećmy";
    adverbial_participle: _, "~ótłszy";
    ),
    // Rwać: 29 words (ssać, zerwać, rwać, zwać, wyrwać, pozwać). Like Złapać.
    conjugation!("rwać", 29, "~ać", like Złapać;
    stem non_past_1_sg: "~- like ogarnąć";
    ),
    // Naświetlić: 27 words (zaokrąglić, uściślić, uwypuklić, spodlić, ponaglić, naglić). Like Strzelić, except in 1 cell: imperative_1 pl.
    conjugation!("naświetlić", 27, "~ić", like Strzelić;
    imperative_1: _, "~ijmy";
    ),
    // Zająć: 24 words (wynająć, ciąć, wyjąć, spiąć, przyjąć, wyżąć). Like Ogarnąć.
    conjugation!("zająć", 24, "~ąć", like Ogarnąć;
    stem non_past_1_sg: "~m- like ogarnąć";
    stem impersonal: "~ę- like ogarnąć";
    ),
    // Zbiec: 24 words (biec, lec, dolec, żec, przebiec, ulec). Like Piec, except in 2 cells: past_1 f, past_1 vir.
    conjugation!("zbiec", 24, "~c", like Piec;
    stem non_past_1_sg: "~gn- like ogarnąć";
    stem past_1_m: "~gł- like zakwitnąć";
    stem impersonal: "~gnię- like ogarnąć";
    past_1: _, "~głam", _, "~gliśmy", _;
    ),
    // Okazać: 22 words (wskazać, pokazać, zakazać, kazać, okazać, skazać). Like Kazić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("okazać", 22, "~zać", like Kazić;
    stem non_past_1_sg: "~ż- like czesać";
    stem past_1_m: "~za- like trzymać";
    stem impersonal: "~zan- like trzymać";
    infinitive: "~zać";
    past_1: _, "~załam", _, "~zaliśmy", _;
    ),
    // Zabrać: 20 words (wybrać, brać, prać, zabrać, pobrać, ubrać). Like Lodowacieć, except in 6 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 vir, imperative_1 pl.
    conjugation!("zabrać", 20, "~~ać", like Lodowacieć;
    stem impersonal: "~~an- like trzymać";
    infinitive: "~~ać";
    non_past_1: "~io~ę", "~ie~zemy";
    non_past_3: _, "~io~ą";
    past_1: _, _, _, "~~aliśmy", _;
    imperative_1: _, "~ie~zmy";
    ),
    // Podać: 20 words (dać, dodać, sprzedać, oddać, wydać, podać). Like Trzymać, except in 1 cell: non_past_3 pl.
    conjugation!("podać", 20, "~ć", [aspect: Perfective], like Trzymać;
    non_past_3: _, "~dzą";
    ),
    // Dostać: 20 words (stać, zostać, wstać, dostać, przestać, wydostać). Like Trzymać, except in 4 cells: non_past_1 sg, non_past_1 pl, non_past_3 pl, imperative_1 pl.
    conjugation!("dostać", 20, "~ć", [aspect: Perfective], like Trzymać;
    non_past_1: "~nę", "~niemy";
    non_past_3: _, "~ną";
    imperative_1: _, "~ńmy";
    ),
    // Zajrzeć: 19 words (brzmieć, drżeć, rżeć, dojrzeć, grzmieć, przyjrzeć). Like Leżeć, except in 1 cell: imperative_1 pl.
    conjugation!("zajrzeć", 19, "~eć", like Leżeć;
    imperative_1: _, "~yjmy";
    ),
    // Lecieć: 19 words (chcieć, przelecieć, lecieć, przylecieć, wylecieć, odlecieć). Like Rzucić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("lecieć", 19, "~cieć", like Rzucić;
    stem past_1_m: "~cia- like trzymać";
    stem impersonal: "~c- like lecieć";
    infinitive: "~cieć";
    past_1: _, "~ciałam", _, "~cieliśmy", _;
    ),
    // Zajmować: 18 words (polować, kreować, sprawować, wykreować, konstatować, skonstatować). Like Googlować, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("zajmować", 18, "~ować", like Googlować;
    stem non_past_1_sg: "~uj- like czesać";
    stem past_1_m: "~owa- like trzymać";
    stem impersonal: "~owan- like trzymać";
    infinitive: "~ować";
    past_1: _, "~owałam", _, "~owaliśmy", _;
    ),
    // Widzieć: 18 words (widzieć, siedzieć, pierdzieć, śmierdzieć, swędzieć, przewidzieć). Like Wychodzić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("widzieć", 18, "~zieć", like Wychodzić;
    stem past_1_m: "~zia- like trzymać";
    stem impersonal: "~z- like lecieć";
    infinitive: "~zieć";
    past_1: _, "~ziałam", _, "~zieliśmy", _;
    ),
    // Bronić: 17 words (drażnić, unieśmiertelnić, spełnić, zatrudnić, wypełnić, uzewnętrznić). Like Przewinąć, except in 6 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir.
    conjugation!("bronić", 17, "~nić", like Przewinąć;
    stem past_1_m: "~ni- like trzymać";
    stem impersonal: "~ni- like baczyć";
    infinitive: "~nić";
    non_past_1: "~nię", "~nimy";
    non_past_3: _, "~nią";
    past_1: _, "~niłam", _, "~niliśmy", _;
    ),
    // Wymodlić: 17 words (solić, golić, modlić, pozwolić, zadowolić, dozwolić). Like Postanowić, except in 2 cells: non_past_1 sg, non_past_3 pl.
    conjugation!("wymodlić", 17, "~o~ić", like Postanowić;
    stem impersonal: "~o~- like baczyć";
    non_past_1: "~o~ę", _;
    non_past_3: _, "~o~ą";
    ),
    // Garnąć: 17 words (kwitnąć, ciągnąć, brnąć, rżnąć, mknąć, garnąć). Like Przewinąć, except in 1 cell: adverbial_participle ant.
    conjugation!("garnąć", 17, "~nąć", [aspect: Imperfective], like Przewinąć;
    stem non_past_1_sg: "~n- like ogarnąć";
    adverbial_participle: _, "~łszy";
    ),
    // Cierpieć: 16 words (cierpieć, kipieć, skrzypieć, zaszumieć, przecierpieć, wykipieć). Like Postawić, except in 5 cells: infinitive, past_1 f, past_1 vir, impersonal, participle pass.
    conjugation!("cierpieć", 16, "~ieć", like Postawić;
    stem past_1_m: "~ia- like trzymać";
    infinitive: "~ieć";
    past_1: _, "~iałam", _, "~ieliśmy", _;
    impersonal: "~iano";
    participle: _, "~iany";
    ),
    // Rozetrzeć: 16 words (wesprzeć, zemrzeć, podetrzeć, rozedrzeć, podeprzeć, wedrzeć).
    conjugation!("rozetrzeć", 16, "~e~~zeć", [aspect: Perfective];
    stem non_past_1_sg: "~e~~- like przetrzeć";
    stem past_1_m: "~~a~ł- like zakwitnąć";
    stem impersonal: "~~a~- like ogarnąć";
    infinitive: "~e~~zeć";
    past_1: _, "~~a~łam", _, "~~a~liśmy", _;
    ),
    // Piąć: 16 words (giąć, miąć, zagiąć, piąć, pomiąć, wypiąć). Like Zakwitnąć, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("piąć", 16, "~iąć", like Zakwitnąć;
    stem past_1_m: "~ią- like trzymać";
    stem impersonal: "~ię- like ogarnąć";
    infinitive: "~iąć";
    past_1: _, "~ięłam", _, "~ięliśmy", _;
    ),
    // Łajać: 16 words (łajać, tajać, krajać, paplać, złajać, wypaplać). Like Rwać.
    conjugation!("łajać", 16, "~ać", like Rwać;
    stem non_past_1_sg: "~- like czesać";
    ),
    // Jechać: 15 words (jechać, przyjechać, rozjechać, przejechać, odjechać, wyjechać). Like Googlować, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("jechać", 15, "~echać", like Googlować;
    stem past_1_m: "~echa- like trzymać";
    stem impersonal: "~echan- like trzymać";
    infinitive: "~echać";
    non_past_1: "~adę", "~edziemy";
    non_past_3: _, "~adą";
    past_1: _, "~echałam", _, "~echaliśmy", _;
    imperative_1: _, "~edźmy";
    ),
    // Robić: 15 words (robić, stanowić, łowić, drobić, żłobić, głowić). Like Postanowić, except in 1 cell: adverbial_participle ant.
    conjugation!("robić", 15, "~o~ić", [aspect: Imperfective], like Postanowić;
    adverbial_participle: _, derived;
    ),
    // Dowieźć: 15 words (wieźć, przewieźć, podwieźć, dowieźć, przywieźć, rozwieźć). Like Googlować, except in 11 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 m, past_1 f, ….
    conjugation!("dowieźć", 15, "~eźć", like Googlować;
    stem impersonal: "~ezi- like baczyć";
    infinitive: "~eźć";
    non_past_1: "~ozę", "~eziemy";
    non_past_3: _, "~ozą";
    past_1: "~ozłem", "~ozłam", _, "~eźliśmy", _;
    past_2: "~ozłeś", _, _, _, _;
    past_3: "~ózł", _, _, _, _;
    imperative_1: _, "~eźmy";
    adverbial_participle: _, "~ózłszy";
    ),
    // Odbyć: 15 words (być, zbyć, dobyć, pozbyć, wydobyć, zdobyć). Like Baczyć, except in 4 cells: non_past_1 sg, non_past_1 pl, non_past_3 pl, imperative_1 pl.
    conjugation!("odbyć", 15, "~yć", like Baczyć;
    stem impersonal: "~y- like ogarnąć";
    non_past_1: "~ędę", "~ędziemy";
    non_past_3: _, "~ędą";
    imperative_1: _, "~ądźmy";
    ),
    // Zleźć: 15 words (leźć, wynaleźć, odnaleźć, wyleźć, doleźć, naleźć). Like Dowieźć, except in 4 cells: non_past_1 sg, non_past_3 pl, past_1 f, participle pass.
    conjugation!("zleźć", 15, "~eźć", like Dowieźć;
    stem past_1_m: "~azł- like zakwitnąć";
    non_past_1: "~ezę", _;
    non_past_3: _, "~ezą";
    past_1: _, "~azłam", _, _, _;
    participle: _, derived;
    ),
    // Zapaść: 15 words (przepaść, spaść, paść, upaść, wypaść, zapaść). Like Googlować, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("zapaść", 15, "~ść", [aspect: Perfective], like Googlować;
    stem non_past_1_sg: "~dn- like ogarnąć";
    stem past_1_m: "~dł- like zakwitnąć";
    stem impersonal: "~dnię- like ogarnąć";
    infinitive: "~ść";
    past_1: _, "~dłam", _, "~dliśmy", _;
    ),
    // Dowozić: 15 words (wozić, przewozić, podwozić, dowozić, przywozić, rozwozić). Like Delikatnieć, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("dowozić", 15, "~ozić", [aspect: Imperfective], like Delikatnieć;
    stem past_1_m: "~oził- like delikatnieć";
    stem impersonal: "~oż- like baczyć";
    infinitive: "~ozić";
    non_past_1: "~ożę", "~ozimy";
    non_past_3: _, "~ożą";
    past_1: _, "~oziłam", _, "~oziliśmy", _;
    imperative_1: _, "~óźmy";
    ),
    // Wyrosnąć: 14 words (rosnąć, odrosnąć, porosnąć, urosnąć, zarosnąć, dorosnąć). Like Googlować, except in 7 cells: infinitive, past_1 m, past_1 f, past_1 vir, past_2 m, past_3 m, ….
    conjugation!("wyrosnąć", 14, "~osnąć", like Googlować;
    stem non_past_1_sg: "~o- like wyrosnąć";
    stem impersonal: "~ośnię- like ogarnąć";
    infinitive: "~osnąć";
    past_1: "~osłem", "~osłam", _, "~ośliśmy", _;
    past_2: "~osłeś", _, _, _, _;
    past_3: "~ósł", _, _, _, _;
    adverbial_participle: _, "~ósłszy";
    ),
    // Przynieść: 14 words (nieść, przynieść, podnieść, wynieść, unieść, wznieść). Like Wyrosnąć, except in 6 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 vir, imperative_1 pl.
    conjugation!("przynieść", 14, "~eść", like Wyrosnąć;
    stem impersonal: "~esi- like baczyć";
    infinitive: "~eść";
    non_past_1: "~osę", "~esiemy";
    non_past_3: _, "~osą";
    past_1: _, _, _, "~eśliśmy", _;
    imperative_1: _, "~eśmy";
    ),
    // Opowiedzieć: 13 words (wiedzieć, powiedzieć, dowiedzieć, wypowiedzieć, podpowiedzieć, zapowiedzieć). Like Podać, except in 4 cells: infinitive, past_1 f, past_1 vir, imperative_1 pl.
    conjugation!("opowiedzieć", 13, "~dzieć", like Podać;
    stem past_1_m: "~dzia- like trzymać";
    stem impersonal: "~dz- like lecieć";
    infinitive: "~dzieć";
    past_1: _, "~działam", _, "~dzieliśmy", _;
    imperative_1: _, "~dzmy";
    ),
    // Siąść: 13 words (wysiąść, usiąść, siąść, osiąść, zsiąść, wsiąść). Like Odbyć, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("siąść", 13, "~ąść", [aspect: Perfective], like Odbyć;
    stem non_past_1_sg: "~ąd- like siąść";
    stem past_1_m: "~adł- like zakwitnąć";
    stem impersonal: "~ądnię- like ogarnąć";
    infinitive: "~ąść";
    past_1: _, "~adłam", _, "~edliśmy", _;
    ),
    // Gnieździć: 13 words (jeździć, ujeździć, gnieździć, zagnieździć, przygwoździć, zajeździć). Like Kazić with `ˇ` after each pattern.
    conjugation!("gnieździć", 13, "~zićˇ", like Kazić with "ˇ";
    ),
    // Zacząć: 12 words (kląć, zacząć, odpocząć, począć, rozpocząć, wszcząć). Like Zająć.
    conjugation!("zacząć", 12, "~ąć", like Zająć;
    stem non_past_1_sg: "~n- like ogarnąć";
    ),
    // Obesłać: 12 words (zesłać, wysłać, przesłać, przysłać, odesłać, podesłać). Like Googlować, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("obesłać", 12, "~słać", [aspect: Perfective], like Googlować;
    stem past_1_m: "~sła- like trzymać";
    stem impersonal: "~słan- like trzymać";
    infinitive: "~słać";
    non_past_1: "~ślę", "~ślemy";
    non_past_3: _, "~ślą";
    past_1: _, "~słałam", _, "~słaliśmy", _;
    imperative_1: _, "~ślijmy";
    ),
    // Przywlec: 12 words (wlec, powlec, zawlec, odwlec, nawlec, wywlec).
    conjugation!("przywlec", 12, "~ec";
    stem past_1_f: "~- like przywlec";
    stem impersonal: "~ecz- like baczyć";
    infinitive: "~ec";
    non_past_1: "~okę|~ekę", "~eczemy";
    non_past_3: _, "~oką|~eką";
    past_1: "~okłem|~ekłem", _, _, "~ekliśmy", _;
    past_2: "~okłeś|~ekłeś", _, _, _, _;
    past_3: "~ókł|~ekł", _, _, _, _;
    conditional_1: "~ókłbym|~ekłbym", _, _, _, _;
    conditional_2: "~ókłbyś|~ekłbyś", _, _, _, _;
    conditional_3: "~ókłby|~ekłby", _, _, _, _;
    imperative_1: _, "~eczmy";
    adverbial_participle: _, "~ókłszy|~ekłszy";
    ),
    // Gryźć: 12 words (gryźć, pogryźć, ugryźć, odgryźć, zagryźć, rozgryźć). Like Wychodzić, except in 4 cells: infinitive, non_past_1 pl, past_1 f, past_1 vir.
    conjugation!("gryźć", 12, "~źć", like Wychodzić;
    stem past_1_m: "~zł- like zakwitnąć";
    stem impersonal: "~zi- like baczyć";
    infinitive: "~źć";
    non_past_1: _, "~ziemy";
    past_1: _, "~złam", _, "~źliśmy", _;
    ),
    // Jeść: 11 words (jeść, najeść, wyjeść, przejeść, ujeść, objeść). Like Siąść, except in 5 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, imperative_1 pl.
    conjugation!("jeść", 11, "~eść", like Siąść;
    stem impersonal: "~edz- like baczyć";
    infinitive: "~eść";
    non_past_1: "~em", "~emy";
    non_past_3: _, "~edzą";
    imperative_1: _, "~edzmy";
    ),
    // Mdlić: 11 words (brakować, świtać, mdlić, zemdlić, dżdżyć, powodzić). Like Delikatnieć, except in 14 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 m, past_1 f, ….
    conjugation!("mdlić", 11, "~ć", like Delikatnieć;
    stem past_1_f: "~łoby- like mdlić";
    infinitive: "~ć";
    non_past_1: derived, derived;
    non_past_3: _, derived;
    past_1: derived, derived, _, derived, _;
    past_2: derived, _, _, _, _;
    past_3: derived, _, _, _, _;
    conditional_1: "~łoby", _, _, "~łoby", _;
    imperative_1: _, derived;
    impersonal: derived;
    verbal_noun: derived;
    ),
    // Spłukać: 10 words (opłakać, spłukać, opłukać, wypłukać, przepłukać, zakrakać). Like Czesać with `ˇ` after each pattern.
    conjugation!("spłukać", 10, "~aćˇ", [aspect: Perfective], like Czesać with "ˇ";
    ),
    // Darzyć: 10 words (mądrzyć, lżyć, mżyć, przedobrzyć, iskrzyć, skrzyć). Like Baczyć, except in 1 cell: imperative_1 pl.
    conjugation!("darzyć", 10, "~yć", like Baczyć;
    imperative_1: _, "~yjmy";
    ),
    // Kraść: 10 words (kraść, podkraść, ukraść, okraść, zakraść, skraść). Like Zapaść.
    conjugation!("kraść", 10, "~ść", like Zapaść;
    stem impersonal: "~dz- like pleść";
    ),
    // Wywieść: 10 words (powieść, uwieść, zawieść, wieść, dowieść, odwieść). Like Jeść, except in 9 cells: non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 m, past_1 f, past_2 m, ….
    conjugation!("wywieść", 10, "~eść", like Jeść;
    stem impersonal: "~edz- like pleść";
    non_past_1: "~odę", "~edziemy";
    non_past_3: _, "~odą";
    past_1: "~odłem", "~odłam", _, _, _;
    past_2: "~odłeś", _, _, _, _;
    past_3: "~ódł", _, _, _, _;
    imperative_1: _, "~edźmy";
    adverbial_participle: _, "~ódłszy";
    ),
    // Przeżreć: 10 words (żreć, pożreć, obeżreć, wyżreć, przeżreć, zeżreć). Like Przetrzeć, except in 3 cells: infinitive, non_past_1 pl, imperative_1 pl.
    conjugation!("przeżreć", 10, "~~eć", like Przetrzeć;
    infinitive: "~~eć";
    non_past_1: _, "~~emy";
    imperative_1: _, "~~yjmy";
    ),
    // Móc: 9 words (wymóc, móc, pomóc, wspomóc, wzmóc, przemóc). Like Dowozić, except in 11 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 m, past_1 f, ….
    conjugation!("móc", 9, "~óc", like Dowozić;
    infinitive: "~óc";
    non_past_1: "~ogę", "~ożemy";
    non_past_3: _, "~ogą";
    past_1: "~ogłem", "~ogłam", _, "~ogliśmy", _;
    past_2: "~ogłeś", _, _, _, _;
    past_3: "~ógł", _, _, _, _;
    imperative_1: _, "~óżmy";
    adverbial_participle: _, "~ógłszy";
    ),
    // Dojść: 9 words (wyjść, przyjść, pójść, dojść, przejść, wzejść). Like Delikatnieć, except in 5 cells: infinitive, past_1 f, past_1 vir, impersonal, verbal_noun.
    conjugation!("dojść", 9, "~jść", [aspect: Perfective], like Delikatnieć;
    stem non_past_1_sg: "~jd- like siąść";
    stem past_1_m: "~szedł- like zakwitnąć";
    infinitive: "~jść";
    past_1: _, "~szłam", _, "~szliśmy", _;
    impersonal: derived;
    verbal_noun: "~jście";
    ),
    // Wpiąć: 9 words (zgiąć, rozpiąć, podgiąć, odpiąć, podpiąć, zmiąć). Like Postanowić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("wpiąć", 9, "~~iąć", [aspect: Perfective], like Postanowić;
    stem non_past_1_sg: "~e~n- like ogarnąć";
    stem past_1_m: "~~ią- like trzymać";
    stem impersonal: "~~ię- like ogarnąć";
    infinitive: "~~iąć";
    past_1: _, "~~ięłam", _, "~~ięliśmy", _;
    ),
    // Naciąć: 9 words (przeciąć, naciąć, wyciąć, pociąć, przyciąć, uciąć). Like Googlować, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("naciąć", 9, "~ciąć", [aspect: Perfective], like Googlować;
    stem non_past_1_sg: "~tn- like ogarnąć";
    stem past_1_m: "~cią- like trzymać";
    stem impersonal: "~cię- like ogarnąć";
    infinitive: "~ciąć";
    past_1: _, "~cięłam", _, "~cięliśmy", _;
    ),
    // Rozumieć: 9 words (rozumieć, umieć, wrzeć, zrozumieć, śmieć, porozumieć). Like Poszaleć.
    conjugation!("rozumieć", 9, "~eć", like Poszaleć;
    stem non_past_1_sg: "~e- like trzymać";
    ),
    // Kłaść: 9 words (iść, kłaść, bóść, nakłaść, przebóść, wniść). Like Kraść.
    conjugation!("kłaść", 9, "~ść", like Kraść;
    stem non_past_1_sg: "~d- like siąść";
    ),
    // Wygasnąć: 9 words (zwisnąć, przygasnąć, dogasnąć, zgasnąć, wskrzesnąć, zaklęsnąć). Like Delikatnieć, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("wygasnąć", 9, "~snąć", [aspect: Perfective], like Delikatnieć;
    stem non_past_1_sg: "~- like wyrosnąć";
    stem past_1_m: "~sł- like zakwitnąć";
    stem impersonal: "~śnię- like wygasnąć";
    infinitive: "~snąć";
    past_1: _, "~słam", _, "~śliśmy", _;
    ),
    // Zwiędnąć: 9 words (więdnąć, ziębnąć, więznąć, zwiędnąć, zziębnąć, uwięznąć). Like Postanowić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("zwiędnąć", 9, "~ę~nąć", like Postanowić;
    stem non_past_1_sg: "~ę~n- like ogarnąć";
    stem past_1_m: "~ą~ł- like zakwitnąć";
    stem impersonal: "~ę~nię- like ogarnąć";
    infinitive: "~ę~nąć";
    past_1: _, "~ę~łam", _, "~ę~liśmy", _;
    ),
    // Strzyc: 7 words (strzec, ostrzec, przestrzec, zastrzec, spostrzec, dostrzec). Like Zbiec, except in 4 cells: non_past_1 sg, non_past_1 pl, non_past_3 pl, imperative_1 pl.
    conjugation!("strzyc", 7, "~c", like Zbiec;
    stem impersonal: "~ż- like baczyć";
    non_past_1: "~gę", "~żemy";
    non_past_3: _, "~gą";
    imperative_1: _, "~żmy";
    ),
    // Przespać: 7 words (przespać, zaspać, wyspać, odespać, dospać, pospać). Like Cisnąć, except in 6 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir.
    conjugation!("przespać", 7, "~s~ać", [aspect: Perfective], like Cisnąć;
    stem past_1_m: "~s~a- like trzymać";
    stem impersonal: "~s~an- like trzymać";
    infinitive: "~s~ać";
    non_past_1: "~ś~ię", "~ś~imy";
    non_past_3: _, "~ś~ią";
    past_1: _, "~s~ałam", _, "~s~aliśmy", _;
    ),
    // Wejść: 6 words (wejść, nadejść, podejść, zejść, rozejść, obejść). Like Lodowacieć, except in 5 cells: infinitive, past_1 f, past_1 vir, impersonal, verbal_noun.
    conjugation!("wejść", 6, "~~jść", [aspect: Perfective], like Lodowacieć;
    stem non_past_1_sg: "~~jd- like siąść";
    stem past_1_m: "~sz~dł- like zakwitnąć";
    infinitive: "~~jść";
    past_1: _, "~~szłam", _, "~~szliśmy", _;
    impersonal: derived;
    verbal_noun: "~~jście";
    ),
    // Zapomnieć: 6 words (zapomnieć, wspomnieć, pachnieć, przypomnieć, pomnieć, wypomnieć). Like Cierpieć, except in 4 cells: non_past_1 sg, non_past_3 pl, imperative_1 pl, adverbial_participle ant.
    conjugation!("zapomnieć", 6, "~ieć", like Cierpieć;
    non_past_1: "~ę", _;
    non_past_3: _, "~ą";
    imperative_1: _, "~ijmy";
    adverbial_participle: _, "~iwszy";
    ),
    // Odebrać: 6 words (zebrać, odebrać, rozebrać, wezbrać, odeprać, podebrać). Like Rozetrzeć, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("odebrać", 6, "~e~~ać", [aspect: Perfective], like Rozetrzeć;
    stem past_1_m: "~e~~a- like trzymać";
    stem impersonal: "~e~~an- like trzymać";
    infinitive: "~e~~ać";
    non_past_1: "~~io~ę", "~~ie~zemy";
    non_past_3: _, "~~io~ą";
    past_1: _, "~e~~ałam", _, "~e~~aliśmy", _;
    imperative_1: _, "~~ie~zmy";
    ),
    // Maznąć: 6 words (grzęznąć, sczeznąć, pośliznąć, bryznąć, maznąć, bluznąć). Like Postanowić, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("maznąć", 6, "~z~ąć", like Postanowić;
    stem past_1_m: "~z~ą- like trzymać";
    stem impersonal: "~ź~ię- like ogarnąć";
    infinitive: "~z~ąć";
    non_past_1: "~z~ę", "~ź~iemy";
    non_past_3: _, "~z~ą";
    past_1: _, "~z~ęłam", _, "~z~ęliśmy", _;
    imperative_1: _, "~ź~ijmy";
    ),
    // Uciec: 6 words (wściec, uciec, wyciec, ściec, dociec, pociec). Like Piec.
    conjugation!("uciec", 6, "~c", [aspect: Perfective], like Piec;
    stem non_past_1_sg: "~kn- like ogarnąć";
    stem impersonal: "~knię- like ogarnąć";
    ),
    // Obciąć: 6 words (odciąć, rozciąć, wciąć, obciąć, podciąć, nadciąć). Like Naciąć.
    conjugation!("obciąć", 6, "~ciąć", [aspect: Perfective], like Naciąć;
    stem non_past_1_sg: "~etn- like ogarnąć";
    ),
    // Rozstrzeliwać: 6 words (wystrzeliwać, ostrzeliwać, przestrzeliwać, zestrzeliwać, odpyskiwać, rozstrzeliwać). Like Czesać, except in 1 cell: adverbial_participle ant.
    conjugation!("rozstrzeliwać", 6, "~ać", [aspect: Imperfective], like Czesać;
    stem non_past_1_sg: "~uj- like czesać";
    adverbial_participle: _, derived;
    ),
    // Podjąć: 5 words (objąć, zdjąć, podjąć, wzdąć, rozjąć). Like Postanowić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("podjąć", 5, "~~ąć", [aspect: Perfective], like Postanowić;
    stem non_past_1_sg: "~e~m- like ogarnąć";
    stem past_1_m: "~~ą- like trzymać";
    stem impersonal: "~~ę- like ogarnąć";
    infinitive: "~~ąć";
    past_1: _, "~~ęłam", _, "~~ęliśmy", _;
    ),
    // Osłonić: 5 words (odsłonić, zasłonić, przesłonić, przysłonić, osłonić). Like Bronić.
    conjugation!("osłonić", 5, "~nić", [aspect: Perfective], like Bronić;
    stem impersonal: "~ni- like osłonić";
    ),
    // Wyprząc: 5 words (sprząc, zaprząc, zaprzysiąc, zaląc, wyprząc). Like Googlować, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("wyprząc", 5, "~ąc", [aspect: Perfective], like Googlować;
    stem past_1_m: "~ągł- like zakwitnąć";
    stem impersonal: "~ęż- like baczyć";
    infinitive: "~ąc";
    non_past_1: "~ęgę", "~ężemy";
    non_past_3: _, "~ęgą";
    past_1: _, "~ęgłam", _, "~ęgliśmy", _;
    imperative_1: _, "~ążmy";
    ),
    // Upamiętnić: 5 words (upamiętnić, urzeczywistnić, zobojętnić, uzdatnić, odkostnić). Like Postawić with `ˇ` after each pattern.
    conjugation!("upamiętnić", 5, "~ićˇ", [aspect: Perfective], like Postawić with "ˇ";
    ),
    // Urzec: 5 words (odrzec, orzec, przyrzec, urzec, zarzec). Like Uciec.
    conjugation!("urzec", 5, "~c", [aspect: Perfective], like Uciec;
    stem impersonal: "~cz- like baczyć";
    ),
    // Ląc: 5 words (przysiąc, wyląc, ląc, krzywoprzysiąc, poprzysiąc). Like Wyprząc, except in 12 cells: non_past_1 sg, non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, non_past_3 pl, ….
    conjugation!("ląc", 5, "~ąc", like Wyprząc;
    non_past_1: "~ęgnę|~ęgę", "~ęgniemy|~ężemy";
    non_past_2: "~ęgniesz|~ężesz", "~ęgniecie|~ężecie";
    non_past_3: "~ęgnie|~ęże", "~ęgną|~ęgą";
    imperative_1: _, "~ęgnijmy|~ążmy";
    imperative_2: "~ęgnij|~ąż", "~ęgnijcie|~ążcie";
    impersonal: "~ęgnięto|~ężono";
    participle: _, "~ęgnięty";
    verbal_noun: "~ęgnięcie";
    ),
    // Chrzcić: 4 words (chrzcić, czcić, uczcić, poczcić). Like Naświetlić, except in 2 cells: non_past_1 sg, non_past_3 pl.
    conjugation!("chrzcić", 4, "~ić", like Naświetlić;
    stem impersonal: "~z- like baczyć";
    non_past_1: "~zę", _;
    non_past_3: _, "~zą";
    ),
    // Uwziąć: 4 words (wziąć, przedsięwziąć, uwziąć, zawziąć). Like Googlować, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("uwziąć", 4, "~ziąć", [aspect: Perfective], like Googlować;
    stem past_1_m: "~zią- like trzymać";
    stem impersonal: "~zię- like ogarnąć";
    infinitive: "~ziąć";
    non_past_1: "~ezmę", "~eźmiemy";
    non_past_3: _, "~ezmą";
    past_1: _, "~zięłam", _, "~zięliśmy", _;
    imperative_1: _, "~eźmijmy";
    ),
    // Doprząść: 4 words (prząść, uprząść, wprząść, doprząść). Like Odbyć, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("doprząść", 4, "~ąść", like Odbyć;
    stem past_1_m: "~ądł- like zakwitnąć";
    stem impersonal: "~ędz- like baczyć";
    infinitive: "~ąść";
    past_1: _, "~ędłam", _, "~ędliśmy", _;
    ),
    // Blednąć: 4 words (blednąć, zblednąć, poblednąć, przyblednąć).
    conjugation!("blednąć", 4, "~e~nąć";
    stem non_past_1_sg: "~e~n- like ogarnąć";
    stem vir: "~e~- like blednąć";
    stem impersonal: "~e~nię- like wygasnąć";
    infinitive: "~e~nąć";
    past_1: "~a~łem|~e~nąłem", "~a~łam|~e~nęłam", "~a~łom|~e~nęłom", _, "~a~łyśmy|~e~nęłyśmy";
    past_2: "~a~łeś|~e~nąłeś", "~a~łaś|~e~nęłaś", "~a~łoś|~e~nęłoś", _, "~a~łyście|~e~nęłyście";
    past_3: "~a~ł|~e~nął", "~a~ła|~e~nęła", "~a~ło|~e~nęło", _, "~a~ły|~e~nęły";
    conditional_1: "~a~łbym|~e~nąłbym", "~a~łabym|~e~nęłabym", "~a~łobym|~e~nęłobym", _, "~a~łybyśmy|~e~nęłybyśmy";
    conditional_2: "~a~łbyś|~e~nąłbyś", "~a~łabyś|~e~nęłabyś", "~a~łobyś|~e~nęłobyś", _, "~a~łybyście|~e~nęłybyście";
    conditional_3: "~a~łby|~e~nąłby", "~a~łaby|~e~nęłaby", "~a~łoby|~e~nęłoby", _, "~a~łyby|~e~nęłyby";
    adverbial_participle: _, "~a~łszy|~e~nąwszy";
    ),
    // Bać: 3 words (bać, postać, obstać). Like Czesać, except in 1 cell: participle pass.
    conjugation!("bać", 3, "~ać", like Czesać;
    stem non_past_1_sg: "~- like broić";
    participle: _, derived;
    ),
    // Boleć: 3 words (woleć, boleć, zaboleć). Like Wymodlić, except in 5 cells: infinitive, past_1 f, past_1 vir, impersonal, participle pass.
    conjugation!("boleć", 3, "~o~eć", like Wymodlić;
    stem past_1_m: "~o~a- like trzymać";
    infinitive: "~o~eć";
    past_1: _, "~o~ałam", _, "~o~eliśmy", _;
    impersonal: "~o~ano";
    participle: _, derived;
    ),
    // Mleć: 3 words (mleć, pleć, opleć). Like Postanowić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("mleć", 3, "~l~ć", like Postanowić;
    stem non_past_1_sg: "~i~l- like czesać";
    stem past_1_m: "~~łł- like zakwitnąć";
    stem impersonal: "~i~l- like baczyć";
    infinitive: "~l~ć";
    past_1: _, "~~łłam", _, "~~łliśmy", _;
    ),
    // Gwizdać: 3 words (gwizdać, wygwizdać, nagwizdać). Like Postanowić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("gwizdać", 3, "~z~ać", like Postanowić;
    stem non_past_1_sg: "~ż~ż- like czesać";
    stem past_1_m: "~z~a- like trzymać";
    stem impersonal: "~z~an- like trzymać";
    infinitive: "~z~ać";
    past_1: _, "~z~ałam", _, "~z~aliśmy", _;
    ),
    // Wykaszleć: 3 words (kaszleć, odkaszleć, wykaszleć). Like Leżeć.
    conjugation!("wykaszleć", 3, "~eć", like Leżeć;
    stem non_past_1_sg: "~- like czesać";
    ),
    // Bździć: 3 words (bździć, zebździć, nabździć). Like Gwizdać, except in 8 cells: infinitive, non_past_1 pl, past_1 f, past_1 vir, imperative_1 pl, impersonal, ….
    conjugation!("bździć", 3, "~ź~zić", like Gwizdać;
    stem past_1_m: "~ź~zi- like trzymać";
    infinitive: "~ź~zić";
    non_past_1: _, "~ź~zimy";
    past_1: _, "~ź~ziłam", _, "~ź~ziliśmy", _;
    imperative_1: _, "~ź~zijmy";
    impersonal: "~ż~żono";
    participle: _, derived;
    verbal_noun: "~ż~żenie";
    ),
    // Mścić: 3 words (mścić, zemścić, pomścić). Like Przespać, except in 5 cells: infinitive, non_past_1 sg, non_past_3 pl, past_1 f, past_1 vir.
    conjugation!("mścić", 3, "~ś~ić", like Przespać;
    stem past_1_m: "~ś~i- like trzymać";
    stem impersonal: "~sz~z- like baczyć";
    infinitive: "~ś~ić";
    non_past_1: "~sz~zę", _;
    non_past_3: _, "~sz~zą";
    past_1: _, "~ś~iłam", _, "~ś~iliśmy", _;
    ),
    // Dnieć: 3 words (dnieć, odechcieć, zachcieć). Like Mdlić, except in 3 cells: infinitive, conditional_1 m, conditional_1 vir.
    conjugation!("dnieć", 3, "~eć", like Mdlić;
    stem past_1_f: "~ałoby- like mdlić";
    infinitive: "~eć";
    conditional_1: "~ałoby", _, _, "~ałoby", _;
    ),
    // Roztrząść: 3 words (zatrząść, strząść, roztrząść). Like Siąść, except in 6 cells: non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, imperative_1 pl.
    conjugation!("roztrząść", 3, "~ąść", [aspect: Perfective], like Siąść;
    stem past_1_m: "~ąsł- like zakwitnąć";
    stem impersonal: "~ęsi- like baczyć";
    non_past_1: "~ęsę", "~ęsiemy";
    non_past_3: _, "~ęsą";
    past_1: _, "~ęsłam", _, "~ęśliśmy", _;
    imperative_1: _, "~ąśmy";
    ),
    // Więzić: 3 words (więzić, uwięzić, rozgałęzić). Like Kazić.
    conjugation!("więzić", 3, "~zić", like Kazić;
    stem impersonal: "~zi- like baczyć";
    ),
    // Upomnieć: 3 words (upomnieć, napomnieć, dopomnieć). Like Zapomnieć.
    conjugation!("upomnieć", 3, "~ieć", [aspect: Perfective], like Zapomnieć;
    stem past_1_m: "~ia- like trzymać";
    ),
    // Druzgotać: 3 words (druzgotać, zdruzgotać, kłopotać). Like Delikatnieć, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("druzgotać", 3, "~tać", like Delikatnieć;
    stem non_past_1_sg: "~c- like druzgotać";
    stem past_1_m: "~tał- like delikatnieć";
    stem impersonal: "~tan- like trzymać";
    infinitive: "~tać";
    past_1: _, "~tałam", _, "~taliśmy", _;
    ),
    // Obeschnąć: 3 words (rozeschnąć, podeschnąć, obeschnąć). Like Rozetrzeć, except in 7 cells: infinitive, past_1 m, past_1 f, past_1 vir, past_2 m, past_3 m, ….
    conjugation!("obeschnąć", 3, "~e~~nąć", [aspect: Perfective], like Rozetrzeć;
    stem non_past_1_sg: "~e~~n- like ogarnąć";
    stem impersonal: "~e~~nię- like ogarnąć";
    infinitive: "~e~~nąć";
    past_1: "~e~~łem", "~e~~łam", _, "~e~~liśmy", _;
    past_2: "~e~~łeś", _, _, _, _;
    past_3: "~~e~ł", _, _, _, _;
    adverbial_participle: _, "~~e~łszy";
    ),
    // Odchwaścić: 3 words (odchwaścić, wytłuścić, zachwaścić). Like Czyścić, except in 1 cell: participle pass.
    conjugation!("odchwaścić", 3, "~ścić", [aspect: Perfective], like Czyścić;
    participle: _, "~szczonyy";
    ),
    // Wyłgać: 3 words (łgać, wyłgać, zełgać). Like Googlować, except in 12 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, ….
    conjugation!("wyłgać", 3, "~gać", like Googlować;
    stem past_1_m: "~ga- like trzymać";
    stem impersonal: "~gan- like trzymać";
    infinitive: "~gać";
    non_past_1: "~żę|~gam", "~żemy|~gamy";
    non_past_2: "~żesz|~gasz", "~żecie|~gacie";
    non_past_3: "~że|~ga", "~żą|~gają";
    past_1: _, "~gałam", _, "~galiśmy", _;
    imperative_1: _, "~żyjmy|~gajmy";
    imperative_2: "~żyj|~gaj", "~żyjcie|~gajcie";
    ),
    // Winien: 1 word (winien). Like Wejść, except in 9 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_3 pl, past_1 f, past_1 vir, ….
    conjugation!("winien", 1, "~ie~", like Wejść;
    stem past_1_m: "~ie~- like delikatnieć";
    infinitive: "~ie~";
    non_past_1: derived, derived;
    non_past_3: _, derived;
    past_1: _, "~~am", _, "~~iśmy", _;
    imperative_1: _, derived;
    adverbial_participle: _, derived;
    verbal_noun: derived;
    ),
    // Brzdękać: 1 word (brzdękać). Like Robić, except in 3 cells: infinitive, past_1 f, past_1 vir.
    conjugation!("brzdękać", 1, "~ę~ć", like Robić;
    stem non_past_1_sg: "~e~- like trzymać";
    stem past_1_m: "~e~ł- like delikatnieć";
    stem impersonal: "~e~n- like trzymać";
    infinitive: "~e~ć";
    past_1: _, "~e~łam", _, "~e~liśmy", _;
    ),
];
