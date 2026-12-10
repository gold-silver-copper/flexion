//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~а`, `слава`: the stem and `а`). A stem in two pieces (`~~а`, `камчатка`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first.

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem gen_sg: \"~- like рокпорт\"`: the slot's cells are `рокпорт`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the declension's it is
/// like, or, in a declension like no other, derived):
/// `nom` (sg, pl)
/// `gen_` (sg, pl)
/// `dat` (sg, pl)
/// `acc` (sg, pl)
/// `ins` (sg, pl)
/// `prep` (sg, pl)
/// `proper_noun_second_case` (part, loc)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem gen_sg: $s1:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(gen_: $c2:tt, $c3:tt;)?
     $(dat: $c4:tt, $c5:tt;)?
     $(acc: $c6:tt, $c7:tt;)?
     $(ins: $c8:tt, $c9:tt;)?
     $(prep: $c10:tt, $c11:tt;)?
     $(proper_noun_second_case: $c12:tt, $c13:tt;)?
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

/// What a declension adds after each pattern of the one it is like (`with "", "о" after "~"`: ``, or `о`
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
    (animacy: $v:ident) => {
        (1, crate::Animacy::$v as u8)
    };
}

/// Every declension learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Declension {
    /// Like `рокпорт`: 1,304 words.
    Рокпорт,
    /// Like `слава`: 549 words.
    Слава,
    /// Like `македония`: 230 words.
    Македония,
    /// Like `люксембург`: 114 words.
    Люксембург,
    /// Like `хиль`: 83 words.
    Хиль,
    /// Like `париж`: 68 words.
    Париж,
    /// Like `алтай`: 65 words.
    Алтай,
    /// Like `дмитрий`: 50 words.
    Дмитрий,
    /// Like `валя`: 44 words.
    Валя,
    /// Like `пермь`: 40 words.
    Пермь,
    /// Like `николаево`: 32 words.
    Николаево,
    /// Like `рыбы`: 29 words.
    Рыбы,
    /// Like `запорожье`: 26 words.
    Запорожье,
    /// Like `катюша`: 25 words.
    Катюша,
    /// Like `рея`: 24 words.
    Рея,
    /// Like `камчатка`: 19 words.
    Камчатка,
    /// Like `дарья`: 18 words.
    Дарья,
    /// Like `николаевская`: 14 words.
    Николаевская,
    /// Like `белоснежка`: 10 words.
    Белоснежка,
    /// Like `варенька`: 10 words.
    Варенька,
    /// Like `азов`: 9 words.
    Азов,
    /// Like `илия`: 9 words.
    Илия,
    /// Like `урожайное`: 9 words.
    Урожайное,
    /// Like `николаевский`: 9 words.
    Николаевский,
    /// Like `писание`: 8 words.
    Писание,
    /// Like `погребки`: 8 words.
    Погребки,
    /// Like `весы`: 7 words.
    Весы,
    /// Like `гавайи`: 7 words.
    Гавайи,
    /// Like `альбац`: 6 words.
    Альбац,
    /// Like `овен`: 6 words.
    Овен,
    /// Like `кремль`: 6 words.
    Кремль,
    /// Like `двина`: 6 words.
    Двина,
    /// Like `олонец`: 4 words.
    Олонец,
    /// Like `лев`: 3 words.
    Лев,
    /// Like `майка`: 3 words.
    Майка,
    /// Like `грозный`: 3 words.
    Грозный,
    /// Like `майя`: 3 words.
    Майя,
    /// Like `николаёнок`: 3 words.
    Николаёнок,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 38] = [
        Declension::Рокпорт,
        Declension::Слава,
        Declension::Македония,
        Declension::Люксембург,
        Declension::Хиль,
        Declension::Париж,
        Declension::Алтай,
        Declension::Дмитрий,
        Declension::Валя,
        Declension::Пермь,
        Declension::Николаево,
        Declension::Рыбы,
        Declension::Запорожье,
        Declension::Катюша,
        Declension::Рея,
        Declension::Камчатка,
        Declension::Дарья,
        Declension::Николаевская,
        Declension::Белоснежка,
        Declension::Варенька,
        Declension::Азов,
        Declension::Илия,
        Declension::Урожайное,
        Declension::Николаевский,
        Declension::Писание,
        Declension::Погребки,
        Declension::Весы,
        Declension::Гавайи,
        Declension::Альбац,
        Declension::Овен,
        Declension::Кремль,
        Declension::Двина,
        Declension::Олонец,
        Declension::Лев,
        Declension::Майка,
        Declension::Грозный,
        Declension::Майя,
        Declension::Николаёнок,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 38] = [
    // Рокпорт: 1,304 words (смолян, христос, юпитер, ирак, рейн, заир).
    declension!("рокпорт", 1304, "~", [gender: Masculine];
    stem gen_sg: "~- like рокпорт";
    nom: "~", _;
    ),
    // Слава: 549 words (украина, москва, канада, герцеговина, коста-рика, мексика). Like Рокпорт, except in 4 cells: gen sg, gen pl, dat sg, ins sg.
    declension!("слава", 549, "~а", like Рокпорт;
    stem lemma: "~- like слава";
    gen_: "~ы", "~";
    dat: "~е", _;
    ins: "~ой|~ою", _;
    ),
    // Македония: 230 words (россия, боливия, босния, бразилия, колумбия, македония).
    declension!("македония", 230, "~я", [gender: Feminine];
    nom: "~я", "~и";
    gen_: "~и", "~й";
    dat: "~и", "~ям";
    acc: "~ю", _;
    ins: "~ей|~ею", _;
    prep: "~и", "~ях";
    ),
    // Люксембург: 114 words (бангкок, архангельск, санкт-петербург, владивосток, выборг, банкок). Like Рокпорт, except in 2 cells: nom pl, ins pl.
    declension!("люксембург", 114, "~", [gender: Masculine, animacy: Inanimate], like Рокпорт;
    nom: _, "~и";
    ins: _, "~ами";
    ),
    // Хиль: 83 words (израиль, господь, чернобыль, брюссель, неаполь, тайвань). Like Македония, except in 7 cells: nom sg, gen sg, gen pl, dat sg, acc sg, ins sg, ….
    declension!("хиль", 83, "~ь", [gender: Masculine], like Македония;
    nom: "~ь", _;
    gen_: "~я", "~ей";
    dat: "~ю", _;
    acc: derived, _;
    ins: "~ем", _;
    prep: "~е", _;
    ),
    // Париж: 68 words (гринвич, париж, ла-манш, смерш, идиш, галич). Like Рокпорт, except in 3 cells: nom pl, gen pl, ins sg.
    declension!("париж", 68, "~", [gender: Masculine], like Рокпорт;
    nom: _, "~и";
    gen_: _, "~ей";
    ins: "~ем", _;
    ),
    // Алтай: 65 words (китай, дунай, бомбей, уругвай, авдей, андрей). Like Хиль, except in 2 cells: nom sg, gen pl.
    declension!("алтай", 65, "~й", [gender: Masculine], like Хиль;
    nom: "~й", _;
    gen_: _, "~ев";
    ),
    // Дмитрий: 50 words (меркурий, дмитрий, григорий, анатолий, евгений, юрий). Like Алтай, except in 1 cell: prep sg.
    declension!("дмитрий", 50, "~й", [gender: Masculine], like Алтай;
    prep: "~и", _;
    ),
    // Валя: 44 words (аня, женя, тоня, генуя, падуя, костя). Like Македония, except in 3 cells: gen pl, dat sg, prep sg.
    declension!("валя", 44, "~я", like Македония;
    gen_: _, "~ь";
    dat: "~е", _;
    prep: "~е", _;
    ),
    // Пермь: 40 words (беларусь, сибирь, парень, казань, пермь, тверь). Like Македония, except in 4 cells: nom sg, gen pl, acc sg, ins sg.
    declension!("пермь", 40, "~ь", [gender: Feminine], like Македония;
    nom: "~ь", _;
    gen_: _, "~ей";
    acc: "~ь", _;
    ins: "~ью", _;
    ),
    // Николаево: 32 words (сараево, рождество, косово, кемерово, иваново, гродно). Like Рокпорт with `` after each pattern (`о` after ~), except in 3 cells: nom pl, gen pl, acc sg.
    declension!("николаево", 32, "~о", like Рокпорт with "", "о" after "~";
    nom: _, "~а";
    gen_: _, "~";
    acc: "~о", _;
    ),
    // Рыбы: 29 words (афины, балканы, альпы, анды, рыбы, чебоксары). Like Рокпорт, except in 6 cells: nom sg, gen sg, gen pl, dat sg, ins sg, prep sg.
    declension!("рыбы", 29, "~ы", [animacy: Inanimate], like Рокпорт;
    nom: "~ы", _;
    gen_: derived, "~";
    dat: derived, _;
    ins: derived, _;
    prep: derived, _;
    ),
    // Запорожье: 26 words (солнце, приднестровье, приморье, подмосковье, запорожье, берестье). Like Хиль, except in 5 cells: nom sg, nom pl, gen pl, dat pl, prep pl.
    declension!("запорожье", 26, "~е", [gender: Neuter, animacy: Inanimate], like Хиль;
    nom: "~е", derived;
    gen_: _, derived;
    dat: _, derived;
    prep: _, derived;
    ),
    // Катюша: 25 words (камбоджа, польша, саша, авдюша, наташа, абуджа). Like Слава, except in 4 cells: nom pl, gen sg, acc pl, ins sg.
    declension!("катюша", 25, "~а", like Слава;
    nom: _, "~и";
    gen_: "~и", _;
    acc: _, "~";
    ins: "~ей|~ею", _;
    ),
    // Рея: 24 words (корея, пангея, адыгея, эритрея, гвинея, прая). Like Валя, except in 1 cell: gen pl.
    declension!("рея", 24, "~я", [gender: Feminine], like Валя;
    gen_: _, "~й";
    ),
    // Камчатка: 19 words (аляска, небраска, глинка, камчатка, чукотка, находка).
    declension!("камчатка", 19, "~~а";
    stem lemma: "~~- like слава";
    nom: _, "~~и";
    gen_: "~~и", "~о~";
    dat: "~~е", "~~ам";
    ins: "~~ой", _;
    prep: "~~е", "~~ах";
    ),
    // Дарья: 18 words (анталья, болонья, вентимилья, наталья, софья, дарья).
    declension!("дарья", 18, "~ья", [gender: Feminine];
    nom: "~ья", "~ьи";
    gen_: "~ьи", "~ий";
    dat: "~ье", "~ьям";
    acc: "~ью", _;
    ins: "~ьей|~ьею", _;
    prep: "~ье", "~ьях";
    ),
    // Николаевская: 14 words (поднебесная, столичная, амурская, электрозаводская, киевская, новослободская).
    declension!("николаевская", 14, "~ая", [gender: Feminine, animacy: Inanimate];
    nom: "~ая", "~ые";
    gen_: "~ой", "~ых";
    dat: "~ой", "~ым";
    acc: "~ую", _;
    ins: "~ой|~ою", _;
    prep: "~ой", "~ых";
    ),
    // Белоснежка: 10 words (снегурочка, чебурашка, белоснежка, золушка, дюймовочка, землячка). Like Камчатка, except in 2 cells: gen pl, ins sg.
    declension!("белоснежка", 10, "~~а", like Камчатка;
    gen_: _, "~е~";
    ins: "~~ой|~~ою", _;
    ),
    // Варенька: 10 words (кузька, катенька, диканька, дашенька, мишенька, машенька).
    declension!("варенька", 10, "~ь~а";
    stem lemma: "~ь~- like слава";
    nom: _, "~ь~и";
    gen_: "~ь~и", "~е~";
    dat: "~ь~е", "~ь~ам";
    ins: "~ь~ой|~ь~ою", _;
    prep: "~ь~е", "~ь~ах";
    ),
    // Азов: 9 words (киров, калинин, азов, уильям, царицын, вилдерс). Like Рокпорт, except in 2 cells: acc sg, acc pl.
    declension!("азов", 9, "~", [gender: Masculine, animacy: Animate], like Рокпорт;
    acc: "~", "~ы";
    ),
    // Илия: 9 words (земля, илья, чечня, санья, амударья, аму-дарья). Like Рея, except in 1 cell: ins sg.
    declension!("илия", 9, "~я", like Рея;
    ins: "~ёй|~ёю", _;
    ),
    // Урожайное: 9 words (лазаревское, южное, каменское, кальмиусское, урожайное, старое). Like Запорожье, except in 5 cells: nom sg, gen sg, dat sg, ins sg, prep sg.
    declension!("урожайное", 9, "~ое", [gender: Neuter, animacy: Inanimate], like Запорожье;
    nom: "~ое", _;
    gen_: "~ого", _;
    dat: "~ому", _;
    ins: "~ым", _;
    prep: "~ом", _;
    ),
    // Николаевский: 9 words (возничий, нижний, ыныкчанский, хмельницкий, кропивницкий, керенский). Like Урожайное, except in 6 cells: nom sg, nom pl, gen pl, dat pl, ins sg, prep pl.
    declension!("николаевский", 9, "~ий", [gender: Masculine], like Урожайное;
    nom: "~ий", "~ие";
    gen_: _, "~их";
    dat: _, "~им";
    ins: "~им", _;
    prep: _, "~их";
    ),
    // Писание: 8 words (умиление, евровидение, благовещение, вознесение, преполовение, родноверие). Like Дмитрий, except in 3 cells: nom sg, nom pl, gen pl.
    declension!("писание", 8, "~е", [gender: Neuter, animacy: Inanimate], like Дмитрий;
    nom: "~е", "~я";
    gen_: _, "~й";
    ),
    // Погребки: 8 words (аппалачи, любавичи, соловки, ессентуки, горки, пологи). Like Рыбы, except in 3 cells: nom sg, nom pl, gen pl.
    declension!("погребки", 8, "~и", [animacy: Inanimate], like Рыбы;
    nom: "~и", "~и";
    gen_: _, "~ов";
    ),
    // Весы: 7 words (нидерланды, близнецы, весы, штаты, каракумы, черновцы). Like Рыбы, except in 1 cell: gen pl.
    declension!("весы", 7, "~ы", [gender: Masculine], like Рыбы;
    gen_: _, "~ов";
    ),
    // Гавайи: 7 words (гималаи, гавайи, пиренеи, сочи, жигули, стабии). Like Погребки, except in 3 cells: gen pl, dat pl, prep pl.
    declension!("гавайи", 7, "~и", [animacy: Inanimate], like Погребки;
    gen_: _, "~ев";
    dat: _, "~ям";
    prep: _, "~ях";
    ),
    // Альбац: 6 words (карловац, вадуц, кац, альбац, королевец, суэц). Like Рокпорт, except in 2 cells: gen pl, ins sg.
    declension!("альбац", 6, "~", [gender: Masculine], like Рокпорт;
    gen_: _, "~ев";
    ins: "~ем", _;
    ),
    // Овен: 6 words (египет, павел, овен, резец, березовец, трускавец). Like Камчатка, except in 2 cells: nom sg, acc sg.
    declension!("овен", 6, "~е~", [gender: Masculine], like Камчатка;
    stem gen_sg: "~~- like рокпорт";
    nom: "~е~", _;
    acc: derived, _;
    ),
    // Кремль: 6 words (викисловарь, кремль, дудь, ирпень, кушнарь, коваль). Like Хиль, except in 1 cell: ins sg.
    declension!("кремль", 6, "~ь", [gender: Masculine], like Хиль;
    ins: "~ём", _;
    ),
    // Двина: 6 words (аддис-абеба, капица, кулеба, таратута, двина, геба). Like Слава, except in 1 cell: acc pl.
    declension!("двина", 6, "~а", like Слава;
    acc: _, "~ы";
    ),
    // Олонец: 4 words (олонец, кременец, торопец, сосновец). Like Овен, except in 5 cells: nom pl, gen pl, dat pl, ins sg, prep pl.
    declension!("олонец", 4, "~е~", [gender: Masculine, animacy: Inanimate], like Овен;
    nom: _, derived;
    gen_: _, derived;
    dat: _, derived;
    ins: "~~ем", _;
    prep: _, derived;
    ),
    // Лев: 3 words (телец, лев, стрелец). Like Варенька, except in 2 cells: nom sg, acc sg.
    declension!("лев", 3, "~е~", [gender: Masculine, animacy: Animate], like Варенька;
    stem gen_sg: "~ь~- like рокпорт";
    nom: "~е~", _;
    acc: derived, _;
    ),
    // Майка: 3 words (майка, ямайка, незнайка).
    declension!("майка", 3, "~й~а";
    stem lemma: "~й~- like слава";
    nom: _, "~й~и";
    gen_: "~й~и", "~е~";
    dat: "~й~е", "~й~ам";
    ins: "~й~ой|~й~ою", _;
    prep: "~й~е", "~й~ах";
    ),
    // Грозный: 3 words (грозный, лукавый, кедровый). Like Урожайное, except in 1 cell: nom sg.
    declension!("грозный", 3, "~ый", [gender: Masculine], like Урожайное;
    nom: "~ый", _;
    ),
    // Майя: 3 words (савойя, майя, джедедайя). Like Валя, except in 1 cell: gen pl.
    declension!("майя", 3, "~я", like Валя;
    gen_: _, "~";
    ),
    // Николаёнок: 3 words (пятачок, дячок, николаёнок). Like Овен, except in 2 cells: nom sg, nom pl.
    declension!("николаёнок", 3, "~о~", [gender: Masculine, animacy: Animate], like Овен;
    nom: "~о~", "~~и";
    ),
];
