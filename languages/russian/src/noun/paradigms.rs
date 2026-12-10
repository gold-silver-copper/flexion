//! The declensions, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~а`, `полнота`: the stem and `а`). A stem in two pieces (`~~а`, `стрелка`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first.

use flexion::Paradigm;

/// Writes one declension: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the declension it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem pl: \"~- like приём\"`: the slot's cells are `приём`'s table's patterns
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
/// `noun_second_case` (part, loc)
macro_rules! declension {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem lemma: $s0:tt;)?
     $(stem pl: $s1:tt;)?
     $(stem gen_sg: $s2:tt;)?
     $(nom: $c0:tt, $c1:tt;)?
     $(gen_: $c2:tt, $c3:tt;)?
     $(dat: $c4:tt, $c5:tt;)?
     $(acc: $c6:tt, $c7:tt;)?
     $(ins: $c8:tt, $c9:tt;)?
     $(prep: $c10:tt, $c11:tt;)?
     $(noun_second_case: $c12:tt, $c13:tt;)?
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
    /// Like `приём`: 36,151 words.
    Приём,
    /// Like `полнота`: 11,704 words.
    Полнота,
    /// Like `скопление`: 8,623 words.
    Скопление,
    /// Like `склонность`: 7,157 words.
    Склонность,
    /// Like `стрелка`: 6,334 words.
    Стрелка,
    /// Like `химия`: 6,253 words.
    Химия,
    /// Like `разок`: 3,220 words.
    Разок,
    /// Like `хлопанье`: 2,549 words.
    Хлопанье,
    /// Like `дорожка`: 2,422 words.
    Дорожка,
    /// Like `сходство`: 2,214 words.
    Сходство,
    /// Like `агнец`: 2,055 words.
    Агнец,
    /// Like `медведь`: 1,889 words.
    Медведь,
    /// Like `щиток`: 1,005 words.
    Щиток,
    /// Like `товарищ`: 906 words.
    Товарищ,
    /// Like `змей`: 640 words.
    Змей,
    /// Like `гений`: 610 words.
    Гений,
    /// Like `шоколадница`: 499 words.
    Шоколадница,
    /// Like `барашек`: 467 words.
    Барашек,
    /// Like `двойка`: 453 words.
    Двойка,
    /// Like `накладная`: 401 words.
    Накладная,
    /// Like `мещанин`: 380 words.
    Мещанин,
    /// Like `ложе`: 316 words.
    Ложе,
    /// Like `ключ`: 267 words.
    Ключ,
    /// Like `зелёный`: 259 words.
    Зелёный,
    /// Like `люлька`: 244 words.
    Люлька,
    /// Like `баня`: 240 words.
    Баня,
    /// Like `аниец`: 239 words.
    Аниец,
    /// Like `червь`: 220 words.
    Червь,
    /// Like `русский`: 216 words.
    Русский,
    /// Like `домашние`: 209 words.
    Домашние,
    /// Like `постав`: 200 words.
    Постав,
    /// Like `счёты`: 198 words.
    Счёты,
    /// Like `батарея`: 188 words.
    Батарея,
    /// Like `второе`: 174 words.
    Второе,
    /// Like `отец`: 172 words.
    Отец,
    /// Like `умелец`: 165 words.
    Умелец,
    /// Like `молочко`: 147 words.
    Молочко,
    /// Like `сватья`: 146 words.
    Сватья,
    /// Like `латы`: 145 words.
    Латы,
    /// Like `мостки`: 137 words.
    Мостки,
    /// Like `фигня`: 123 words.
    Фигня,
    /// Like `орлёнок`: 120 words.
    Орлёнок,
    /// Like `подворотня`: 114 words.
    Подворотня,
    /// Like `бельё`: 112 words.
    Бельё,
    /// Like `ясли`: 111 words.
    Ясли,
    /// Like `гривна`: 106 words.
    Гривна,
    /// Like `камень`: 104 words.
    Камень,
    /// Like `нападки`: 98 words.
    Нападки,
    /// Like `гусёк`: 83 words.
    Гусёк,
    /// Like `спальня`: 80 words.
    Спальня,
    /// Like `заведующий`: 78 words.
    Заведующий,
    /// Like `штрафной`: 77 words.
    Штрафной,
    /// Like `достопримечательность`: 75 words.
    Достопримечательность,
    /// Like `кулички`: 74 words.
    Кулички,
    /// Like `ядро`: 60 words.
    Ядро,
    /// Like `месяц`: 56 words.
    Месяц,
    /// Like `внучонок`: 55 words.
    Внучонок,
    /// Like `раз`: 52 words.
    Раз,
    /// Like `свеча`: 50 words.
    Свеча,
    /// Like `недра`: 47 words.
    Недра,
    /// Like `каракуля`: 41 words.
    Каракуля,
    /// Like `котище`: 39 words.
    Котище,
    /// Like `делёж`: 36 words.
    Делёж,
    /// Like `съезжая`: 33 words.
    Съезжая,
    /// Like `горючее`: 32 words.
    Горючее,
    /// Like `кешью`: 31 words.
    Кешью,
    /// Like `дрязги`: 30 words.
    Дрязги,
    /// Like `бой`: 29 words.
    Бой,
    /// Like `шов`: 29 words.
    Шов,
    /// Like `статья`: 28 words.
    Статья,
    /// Like `егерь`: 27 words.
    Егерь,
    /// Like `верея`: 27 words.
    Верея,
    /// Like `деревня`: 26 words.
    Деревня,
    /// Like `член`: 25 words.
    Член,
    /// Like `акцентировка`: 24 words.
    Акцентировка,
    /// Like `звезда`: 24 words.
    Звезда,
    /// Like `помочь`: 23 words.
    Помочь,
    /// Like `голец`: 23 words.
    Голец,
    /// Like `божество`: 22 words.
    Божество,
    /// Like `костёр`: 20 words.
    Костёр,
    /// Like `тельце`: 20 words.
    Тельце,
    /// Like `ребро`: 20 words.
    Ребро,
    /// Like `деньги`: 19 words.
    Деньги,
    /// Like `сенцы`: 19 words.
    Сенцы,
    /// Like `маракуйя`: 19 words.
    Маракуйя,
    /// Like `устье`: 18 words.
    Устье,
    /// Like `клин`: 18 words.
    Клин,
    /// Like `меринос`: 17 words.
    Меринос,
    /// Like `кокцинеллида`: 16 words.
    Кокцинеллида,
    /// Like `детище`: 16 words.
    Детище,
    /// Like `крыло`: 16 words.
    Крыло,
    /// Like `побои`: 15 words.
    Побои,
    /// Like `колёсико`: 15 words.
    Колёсико,
    /// Like `анкара`: 15 words.
    Анкара,
    /// Like `дух`: 14 words.
    Дух,
    /// Like `день`: 14 words.
    День,
    /// Like `зло`: 14 words.
    Зло,
    /// Like `бойня`: 14 words.
    Бойня,
    /// Like `ручеёк`: 14 words.
    Ручеёк,
    /// Like `губоцветные`: 13 words.
    Губоцветные,
    /// Like `котёночек`: 13 words.
    Котёночек,
    /// Like `плюхино`: 13 words.
    Плюхино,
    /// Like `сердце`: 12 words.
    Сердце,
    /// Like `фекалии`: 12 words.
    Фекалии,
    /// Like `кольцо`: 12 words.
    Кольцо,
    /// Like `рыльце`: 12 words.
    Рыльце,
    /// Like `имя`: 12 words.
    Имя,
    /// Like `усадьба`: 12 words.
    Усадьба,
    /// Like `гнездо`: 11 words.
    Гнездо,
    /// Like `валенок`: 11 words.
    Валенок,
    /// Like `счёт`: 11 words.
    Счёт,
    /// Like `прения`: 11 words.
    Прения,
    /// Like `кукла`: 9 words.
    Кукла,
    /// Like `перешеек`: 9 words.
    Перешеек,
    /// Like `объедья`: 9 words.
    Объедья,
    /// Like `череда`: 9 words.
    Череда,
    /// Like `горе`: 8 words.
    Горе,
    /// Like `плечо`: 8 words.
    Плечо,
    /// Like `мощи`: 7 words.
    Мощи,
    /// Like `лапоть`: 7 words.
    Лапоть,
    /// Like `передняя`: 7 words.
    Передняя,
    /// Like `стекло`: 7 words.
    Стекло,
    /// Like `заём`: 7 words.
    Заём,
    /// Like `весна`: 7 words.
    Весна,
    /// Like `калашников`: 7 words.
    Калашников,
    /// Like `дитё`: 7 words.
    Дитё,
    /// Like `любовь`: 7 words.
    Любовь,
    /// Like `выдача`: 7 words.
    Выдача,
    /// Like `млекопитающее`: 7 words.
    Млекопитающее,
    /// Like `сиверко`: 6 words.
    Сиверко,
    /// Like `осётр`: 6 words.
    Осётр,
    /// Like `юноша`: 6 words.
    Юноша,
    /// Like `чечётка`: 6 words.
    Чечётка,
    /// Like `полгода`: 6 words.
    Полгода,
    /// Like `герц`: 6 words.
    Герц,
    /// Like `зеленя`: 6 words.
    Зеленя,
    /// Like `исайя`: 6 words.
    Исайя,
    /// Like `огонь`: 5 words.
    Огонь,
    /// Like `кухня`: 5 words.
    Кухня,
    /// Like `боец`: 5 words.
    Боец,
    /// Like `козлы`: 5 words.
    Козлы,
    /// Like `репей`: 5 words.
    Репей,
    /// Like `татарин`: 5 words.
    Татарин,
    /// Like `хозяин`: 5 words.
    Хозяин,
    /// Like `ботиночек`: 5 words.
    Ботиночек,
    /// Like `полкроны`: 5 words.
    Полкроны,
    /// Like `семя`: 4 words.
    Семя,
    /// Like `небо`: 4 words.
    Небо,
    /// Like `судно`: 4 words.
    Судно,
    /// Like `улей`: 4 words.
    Улей,
    /// Like `учащийся`: 4 words.
    Учащийся,
    /// Like `лишай`: 4 words.
    Лишай,
    /// Like `капли`: 4 words.
    Капли,
    /// Like `пресмыкающееся`: 4 words.
    Пресмыкающееся,
    /// Like `остриё`: 4 words.
    Остриё,
    /// Like `ничья`: 4 words.
    Ничья,
    /// Like `яйки`: 4 words.
    Яйки,
    /// Like `торока`: 4 words.
    Торока,
    /// Like `сынуля`: 4 words.
    Сынуля,
    /// Like `карло`: 4 words.
    Карло,
    /// Like `дитятко`: 4 words.
    Дитятко,
    /// Like `тиса`: 4 words.
    Тиса,
    /// Like `тамада`: 4 words.
    Тамада,
    /// Like `глаз`: 3 words.
    Глаз,
    /// Like `земля`: 3 words.
    Земля,
    /// Like `мать`: 3 words.
    Мать,
    /// Like `путь`: 3 words.
    Путь,
    /// Like `что`: 3 words.
    Что,
    /// Like `лёд`: 3 words.
    Лёд,
    /// Like `сколько`: 3 words.
    Сколько,
    /// Like `князь`: 3 words.
    Князь,
    /// Like `кто`: 3 words.
    Кто,
    /// Like `дрянь`: 3 words.
    Дрянь,
    /// Like `епитимья`: 3 words.
    Епитимья,
    /// Like `дверца`: 3 words.
    Дверца,
    /// Like `получеловек`: 3 words.
    Получеловек,
    /// Like `морячка`: 3 words.
    Морячка,
    /// Like `бий`: 3 words.
    Бий,
    /// Like `оладий`: 1 word.
    Оладий,
    /// Like `проводины`: 1 word.
    Проводины,
}

impl Declension {
    /// Every declension, in order.
    pub const ALL: [Declension; 180] = [
        Declension::Приём,
        Declension::Полнота,
        Declension::Скопление,
        Declension::Склонность,
        Declension::Стрелка,
        Declension::Химия,
        Declension::Разок,
        Declension::Хлопанье,
        Declension::Дорожка,
        Declension::Сходство,
        Declension::Агнец,
        Declension::Медведь,
        Declension::Щиток,
        Declension::Товарищ,
        Declension::Змей,
        Declension::Гений,
        Declension::Шоколадница,
        Declension::Барашек,
        Declension::Двойка,
        Declension::Накладная,
        Declension::Мещанин,
        Declension::Ложе,
        Declension::Ключ,
        Declension::Зелёный,
        Declension::Люлька,
        Declension::Баня,
        Declension::Аниец,
        Declension::Червь,
        Declension::Русский,
        Declension::Домашние,
        Declension::Постав,
        Declension::Счёты,
        Declension::Батарея,
        Declension::Второе,
        Declension::Отец,
        Declension::Умелец,
        Declension::Молочко,
        Declension::Сватья,
        Declension::Латы,
        Declension::Мостки,
        Declension::Фигня,
        Declension::Орлёнок,
        Declension::Подворотня,
        Declension::Бельё,
        Declension::Ясли,
        Declension::Гривна,
        Declension::Камень,
        Declension::Нападки,
        Declension::Гусёк,
        Declension::Спальня,
        Declension::Заведующий,
        Declension::Штрафной,
        Declension::Достопримечательность,
        Declension::Кулички,
        Declension::Ядро,
        Declension::Месяц,
        Declension::Внучонок,
        Declension::Раз,
        Declension::Свеча,
        Declension::Недра,
        Declension::Каракуля,
        Declension::Котище,
        Declension::Делёж,
        Declension::Съезжая,
        Declension::Горючее,
        Declension::Кешью,
        Declension::Дрязги,
        Declension::Бой,
        Declension::Шов,
        Declension::Статья,
        Declension::Егерь,
        Declension::Верея,
        Declension::Деревня,
        Declension::Член,
        Declension::Акцентировка,
        Declension::Звезда,
        Declension::Помочь,
        Declension::Голец,
        Declension::Божество,
        Declension::Костёр,
        Declension::Тельце,
        Declension::Ребро,
        Declension::Деньги,
        Declension::Сенцы,
        Declension::Маракуйя,
        Declension::Устье,
        Declension::Клин,
        Declension::Меринос,
        Declension::Кокцинеллида,
        Declension::Детище,
        Declension::Крыло,
        Declension::Побои,
        Declension::Колёсико,
        Declension::Анкара,
        Declension::Дух,
        Declension::День,
        Declension::Зло,
        Declension::Бойня,
        Declension::Ручеёк,
        Declension::Губоцветные,
        Declension::Котёночек,
        Declension::Плюхино,
        Declension::Сердце,
        Declension::Фекалии,
        Declension::Кольцо,
        Declension::Рыльце,
        Declension::Имя,
        Declension::Усадьба,
        Declension::Гнездо,
        Declension::Валенок,
        Declension::Счёт,
        Declension::Прения,
        Declension::Кукла,
        Declension::Перешеек,
        Declension::Объедья,
        Declension::Череда,
        Declension::Горе,
        Declension::Плечо,
        Declension::Мощи,
        Declension::Лапоть,
        Declension::Передняя,
        Declension::Стекло,
        Declension::Заём,
        Declension::Весна,
        Declension::Калашников,
        Declension::Дитё,
        Declension::Любовь,
        Declension::Выдача,
        Declension::Млекопитающее,
        Declension::Сиверко,
        Declension::Осётр,
        Declension::Юноша,
        Declension::Чечётка,
        Declension::Полгода,
        Declension::Герц,
        Declension::Зеленя,
        Declension::Исайя,
        Declension::Огонь,
        Declension::Кухня,
        Declension::Боец,
        Declension::Козлы,
        Declension::Репей,
        Declension::Татарин,
        Declension::Хозяин,
        Declension::Ботиночек,
        Declension::Полкроны,
        Declension::Семя,
        Declension::Небо,
        Declension::Судно,
        Declension::Улей,
        Declension::Учащийся,
        Declension::Лишай,
        Declension::Капли,
        Declension::Пресмыкающееся,
        Declension::Остриё,
        Declension::Ничья,
        Declension::Яйки,
        Declension::Торока,
        Declension::Сынуля,
        Declension::Карло,
        Declension::Дитятко,
        Declension::Тиса,
        Declension::Тамада,
        Declension::Глаз,
        Declension::Земля,
        Declension::Мать,
        Declension::Путь,
        Declension::Что,
        Declension::Лёд,
        Declension::Сколько,
        Declension::Князь,
        Declension::Кто,
        Declension::Дрянь,
        Declension::Епитимья,
        Declension::Дверца,
        Declension::Получеловек,
        Declension::Морячка,
        Declension::Бий,
        Declension::Оладий,
        Declension::Проводины,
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

pub(super) static DECLENSIONS: [Paradigm<'static>; 180] = [
    // Приём: 36,151 words (указ, кот, зонтик, бортник, бочаг, бредник).
    declension!("приём", 36151, "~", [gender: Masculine];
    stem pl: "~- like приём";
    stem gen_sg: "~- like приём";
    nom: "~", _;
    noun_second_case: derived, _;
    ),
    // Полнота: 11,704 words (собака, былица, масленица, царица, вата, лисица). Like Приём, except in 2 cells: gen pl, noun_second_case loc.
    declension!("полнота", 11704, "~а", [gender: Feminine], like Приём;
    stem lemma: "~- like полнота";
    stem gen_sg: "~- like полнота";
    gen_: _, "~";
    noun_second_case: _, derived;
    ),
    // Скопление: 8,623 words (произношение, лезвие, распятие, деревенение, лесонасаждение, ведение).
    declension!("скопление", 8623, "~е", [gender: Neuter, animacy: Inanimate];
    stem pl: "~- like скопление";
    stem gen_sg: "~- like скопление";
    nom: "~е", _;
    ),
    // Склонность: 7,157 words (знать, весь, гласность, деревянность, дверь, ртуть). Like Скопление, except in 1 cell: nom sg.
    declension!("склонность", 7157, "~ь", [gender: Feminine, animacy: Inanimate], like Скопление;
    stem pl: "~- like склонность";
    stem gen_sg: "~- like склонность";
    nom: "~ь", _;
    ),
    // Стрелка: 6,334 words (водка, цыпка, жилка, лесопилка, доска, сумка).
    declension!("стрелка", 6334, "~~а", [gender: Feminine];
    stem lemma: "~~- like полнота";
    stem gen_sg: "~~- like стрелка";
    nom: _, "~~и";
    gen_: _, "~о~";
    dat: _, "~~ам";
    ins: _, "~~ами";
    prep: _, "~~ах";
    ),
    // Химия: 6,253 words (анархия, библия, биология, академия, армия, авиация). Like Склонность, except in 3 cells: gen pl, ins sg, noun_second_case loc.
    declension!("химия", 6253, "~я", [gender: Feminine, animacy: Inanimate], like Склонность;
    stem lemma: "~- like химия";
    gen_: _, "~й";
    ins: "~ей|~ею", _;
    noun_second_case: _, derived;
    ),
    // Разок: 3,220 words (все, брачущиеся, брачующиеся, адажио, полпути, разок).
    declension!("разок", 3220, "~";
    stem gen_sg: "~- like пенни";
    nom: "~", "~";
    gen_: _, "~";
    dat: _, "~";
    ins: _, "~";
    prep: _, "~";
    ),
    // Хлопанье: 2,549 words (запястье, воскресенье, варенье, воспитанье, отчаянье, уединенье).
    declension!("хлопанье", 2549, "~ье", [gender: Neuter, animacy: Inanimate];
    stem gen_sg: "~ь- like медведь";
    nom: "~ье", "~ья";
    gen_: _, "~ий";
    dat: _, "~ьям";
    ins: _, "~ьями";
    prep: _, "~ьях";
    noun_second_case: derived, _;
    ),
    // Дорожка: 2,422 words (быличка, палочка, мошка, бабочка, девушка, девочка). Like Стрелка, except in 1 cell: gen pl.
    declension!("дорожка", 2422, "~~а", like Стрелка;
    gen_: _, "~е~";
    ),
    // Сходство: 2,214 words (буево, бёрдо, око, лето, жало, горло). Like Ключ with `` after each pattern (`о` after ~), except in 2 cells: nom pl, gen pl.
    declension!("сходство", 2214, "~о", [gender: Neuter, animacy: Inanimate], like Ключ with "", "о" after "~";
    nom: _, "~а";
    gen_: _, "~";
    ),
    // Агнец: 2,055 words (левантинец, древоточец, марганец, самозванец, разночинец, ньюйоркец). Like Стрелка, except in 2 cells: nom sg, acc sg.
    declension!("агнец", 2055, "~е~", [gender: Masculine], like Стрелка;
    stem pl: "~~- like агнец";
    stem gen_sg: "~~- like агнец";
    nom: "~е~", _;
    acc: derived, _;
    ),
    // Медведь: 1,889 words (сшиватель, июнь, июль, олень, автомобиль, чернобыль). Like Скопление, except in 2 cells: nom sg, noun_second_case part.
    declension!("медведь", 1889, "~ь", [gender: Masculine], like Скопление;
    stem pl: "~- like склонность";
    stem gen_sg: "~- like медведь";
    nom: "~ь", _;
    noun_second_case: derived, _;
    ),
    // Щиток: 1,005 words (щенок, бесёнок, лесок, замок, носок, подросток). Like Агнец, except in 4 cells: nom sg, nom pl, gen pl, noun_second_case part.
    declension!("щиток", 1005, "~о~", [gender: Masculine], like Агнец;
    stem gen_sg: "~~- like приём";
    nom: "~о~", "~~и";
    gen_: _, "~~ов";
    noun_second_case: derived, _;
    ),
    // Товарищ: 906 words (туш, треш, раж, товарищ, дервиш, путч). Like Приём, except in 1 cell: noun_second_case loc.
    declension!("товарищ", 906, "~", [gender: Masculine], like Приём;
    stem pl: "~- like товарищ";
    stem gen_sg: "~- like агнец";
    noun_second_case: _, derived;
    ),
    // Змей: 640 words (май, гей, вертухай, елей, герой, случай). Like Медведь, except in 2 cells: nom sg, gen pl.
    declension!("змей", 640, "~й", [gender: Masculine], like Медведь;
    nom: "~й", _;
    gen_: _, "~ев";
    ),
    // Гений: 610 words (калий, меркурий, гений, гравий, литий, кремний). Like Змей.
    declension!("гений", 610, "~й", [gender: Masculine], like Змей;
    stem gen_sg: "~- like скопление";
    ),
    // Шоколадница: 499 words (пицца, ладоша, кожа, чаша, мульча, грыжа). Like Полнота, except in 1 cell: ins sg.
    declension!("шоколадница", 499, "~а", like Полнота;
    ins: "~ей|~ею", _;
    ),
    // Барашек: 467 words (горошек, излишек, камешек, гривенничек, кусочек, орешек). Like Щиток, except in 2 cells: nom sg, noun_second_case loc.
    declension!("барашек", 467, "~е~", [gender: Masculine], like Щиток;
    nom: "~е~", _;
    noun_second_case: _, derived;
    ),
    // Двойка: 453 words (копейка, скамейка, ищейка, лайка, австрийка, лейка).
    declension!("двойка", 453, "~й~а", [gender: Feminine];
    stem lemma: "~й~- like полнота";
    stem gen_sg: "~й~- like стрелка";
    nom: _, "~й~и";
    gen_: _, "~е~";
    dat: _, "~й~ам";
    ins: _, "~й~ами";
    prep: _, "~й~ах";
    ),
    // Накладная: 401 words (деревообделочная, детская, гостиная, ванная, кладовая, уборная).
    declension!("накладная", 401, "~ая", [gender: Feminine];
    stem pl: "~ы- like накладная";
    stem gen_sg: "~о- like накладная";
    nom: "~ая", _;
    acc: "~ую", _;
    ),
    // Мещанин: 380 words (господин, англичанин, россиянин, гражданин, новоангличанин, крестьянин). Like Сходство, except in 2 cells: nom sg, nom pl.
    declension!("мещанин", 380, "~ин", [gender: Masculine, animacy: Animate], like Сходство;
    stem gen_sg: "~ин- like сходство";
    nom: "~ин", "~е";
    ),
    // Ложе: 316 words (солнце, вече, училище, кладбище, ложе, пристанище). Like Товарищ with `` after each pattern (`е` after ~), except in 2 cells: nom pl, gen pl.
    declension!("ложе", 316, "~е", [animacy: Inanimate], like Товарищ with "", "е" after "~";
    nom: _, "~а";
    gen_: _, "~";
    ),
    // Ключ: 267 words (борщ, карандаш, врач, сыч, нож, меч). Like Товарищ.
    declension!("ключ", 267, "~", [gender: Masculine], like Товарищ;
    stem gen_sg: "~- like сходство";
    ),
    // Зелёный: 259 words (белый, чёрный, беспризорный, коридорный, левый, красный). Like Накладная, except in 6 cells: nom sg, gen sg, dat sg, acc sg, ins sg, prep sg.
    declension!("зелёный", 259, "~ый", [gender: Masculine], like Накладная;
    nom: "~ый", _;
    gen_: "~ого", _;
    dat: "~ому", _;
    acc: derived, _;
    ins: "~ым", _;
    prep: "~ом", _;
    ),
    // Люлька: 244 words (пенька, пиписька, кухонька, батенька, калька, свистулька).
    declension!("люлька", 244, "~ь~а";
    stem lemma: "~ь~- like полнота";
    stem gen_sg: "~ь~- like стрелка";
    nom: _, "~ь~и";
    gen_: _, "~е~";
    dat: _, "~ь~ам";
    ins: _, "~ь~ами";
    prep: _, "~ь~ах";
    ),
    // Баня: 240 words (братыня, неделя, буря, няня, княгиня, тётя). Like Химия, except in 1 cell: gen pl.
    declension!("баня", 240, "~я", like Химия;
    stem gen_sg: "~- like баня";
    gen_: _, "~ь";
    ),
    // Аниец: 239 words (австриец, австралиец, ариец, белогвардеец, китаец, византиец). Like Двойка, except in 2 cells: nom sg, acc sg.
    declension!("аниец", 239, "~е~", [gender: Masculine, animacy: Animate], like Двойка;
    stem pl: "~й~- like агнец";
    stem gen_sg: "~й~- like агнец";
    nom: "~е~", _;
    acc: derived, _;
    ),
    // Червь: 220 words (царь, рубль, кремль, дождь, январь, февраль). Like Медведь, except in 1 cell: ins sg.
    declension!("червь", 220, "~ь", [gender: Masculine], like Медведь;
    ins: "~ём", _;
    ),
    // Русский: 216 words (русский, сербскохорватский, английский, норвежский, китайский, немецкий). Like Зелёный, except in 2 cells: nom sg, ins sg.
    declension!("русский", 216, "~ий", [gender: Masculine], like Зелёный;
    stem pl: "~и- like накладная";
    nom: "~ий", _;
    ins: "~им", _;
    ),
    // Домашние: 209 words (немногие, сколькие, данные, чаевые, присные, месячные).
    declension!("домашние", 209, "~е";
    stem pl: "~- like накладная";
    nom: "~е", _;
    ),
    // Постав: 200 words (дом, лес, город, пояс, адрес, бок). Like Приём, except in 1 cell: nom pl.
    declension!("постав", 200, "~", [gender: Masculine], like Приём;
    nom: _, "~а";
    ),
    // Счёты: 198 words (часы, роды, древоеды, щипцы, боеприпасы, французы). Like Приём, except in 6 cells: nom sg, gen sg, dat sg, ins sg, prep sg, noun_second_case loc.
    declension!("счёты", 198, "~ы", [gender: Masculine], like Приём;
    nom: "~ы", _;
    gen_: derived, _;
    dat: derived, _;
    ins: derived, _;
    prep: derived, _;
    noun_second_case: _, derived;
    ),
    // Батарея: 188 words (статуя, стая, шея, идея, затея, фея). Like Баня, except in 1 cell: gen pl.
    declension!("батарея", 188, "~я", [gender: Feminine], like Баня;
    gen_: _, "~й";
    ),
    // Второе: 174 words (былое, насекомое, существительное, числительное, многое, животное). Like Зелёный.
    declension!("второе", 174, "~ое", [gender: Neuter], like Зелёный;
    stem lemma: "~ое- like второе";
    ),
    // Отец: 172 words (отец, свинец, ветер, творец, дворец, узел). Like Барашек.
    declension!("отец", 172, "~е~", [gender: Masculine], like Барашек;
    stem pl: "~~- like приём";
    ),
    // Умелец: 165 words (палец, комсомолец, земледелец, бразилец, владелец, анголец). Like Люлька, except in 2 cells: nom sg, acc sg.
    declension!("умелец", 165, "~е~", [gender: Masculine], like Люлька;
    stem pl: "~ь~- like агнец";
    stem gen_sg: "~ь~- like агнец";
    nom: "~е~", _;
    acc: derived, _;
    ),
    // Молочко: 147 words (семечко, колено, батько, яичко, тепло, окошко). Like Барашек, except in 2 cells: nom sg, gen pl.
    declension!("молочко", 147, "~~о", like Барашек;
    nom: "~~о", _;
    gen_: _, "~е~";
    ),
    // Сватья: 146 words (гостья, авиаэскадрилья, келья, тортилья, колдунья, тигринья). Like Хлопанье, except in 1 cell: nom pl.
    declension!("сватья", 146, "~ья", [gender: Feminine], like Хлопанье;
    stem lemma: "~ь- like химия";
    stem gen_sg: "~ь- like баня";
    nom: _, "~ьи";
    ),
    // Латы: 145 words (цимбалы, каникулы, шахматы, именины, бакенбарды, волосы). Like Счёты, except in 1 cell: gen pl.
    declension!("латы", 145, "~ы", [gender: Feminine, animacy: Inanimate], like Счёты;
    gen_: _, "~";
    ),
    // Мостки: 137 words (древпластики, духи, щипчики, мозги, падонки, очки). Like Товарищ, except in 2 cells: nom sg, gen pl.
    declension!("мостки", 137, "~и", [gender: Masculine, animacy: Inanimate], like Товарищ;
    stem gen_sg: "~и- like пенни";
    nom: "~и", _;
    gen_: _, "~ов";
    ),
    // Фигня: 123 words (ступня, стезя, простыня, тля, хуйня, броня). Like Баня.
    declension!("фигня", 123, "~я", [gender: Feminine], like Баня;
    stem pl: "~- like склонность";
    stem gen_sg: "~- like заря";
    ),
    // Орлёнок: 120 words (телёнок, октябрёнок, поросёнок, жеребёнок, ягнёнок, козлёнок).
    declension!("орлёнок", 120, "~ёнок", [gender: Masculine, animacy: Animate];
    stem pl: "~ят- like сходство";
    stem gen_sg: "~ёнк- like сходство";
    nom: "~ёнок", _;
    ),
    // Подворотня: 114 words (вишня, песня, бушня, башня, пекарня, таможня). Like Дорожка, except in 3 cells: dat pl, ins pl, prep pl.
    declension!("подворотня", 114, "~~я", [gender: Feminine, animacy: Inanimate], like Дорожка;
    stem lemma: "~~- like химия";
    stem gen_sg: "~~- like баня";
    dat: _, "~~ям";
    ins: _, "~~ями";
    prep: _, "~~ях";
    ),
    // Бельё: 112 words (копьё, питьё, ружьё, битьё, враньё, сырьё). Like Хлопанье, except in 2 cells: nom sg, ins sg.
    declension!("бельё", 112, "~ьё", [gender: Neuter, animacy: Inanimate], like Хлопанье;
    stem pl: "~- like жнивьё";
    nom: "~ьё", _;
    ins: "~ьём", _;
    ),
    // Ясли: 111 words (люди, кости, черви, внутренности, вожжи, ясли). Like Медведь, except in 5 cells: nom sg, gen sg, dat sg, ins sg, prep sg.
    declension!("ясли", 111, "~и", [animacy: Inanimate], like Медведь;
    nom: "~и", _;
    gen_: derived, _;
    dat: derived, _;
    ins: derived, _;
    prep: derived, _;
    ),
    // Гривна: 106 words (овца, сосна, домна, царевна, гривна, кошма). Like Дорожка, except in 1 cell: nom pl.
    declension!("гривна", 106, "~~а", [gender: Feminine], like Дорожка;
    stem gen_sg: "~~- like полнота";
    nom: _, "~~ы";
    ),
    // Камень: 104 words (бредень, оборотень, камень, парень, полдень, кашель). Like Подворотня, except in 3 cells: nom sg, acc sg, noun_second_case part.
    declension!("камень", 104, "~е~ь", [gender: Masculine], like Подворотня;
    stem pl: "~~- like склонность";
    stem gen_sg: "~~- like медведь";
    nom: "~е~ь", _;
    acc: derived, _;
    noun_second_case: derived, _;
    ),
    // Нападки: 98 words (лесопосадки, плавки, сутки, сливки, колготки, поминки). Like Стрелка, except in 6 cells: nom sg, gen sg, dat sg, acc sg, ins sg, prep sg.
    declension!("нападки", 98, "~~и", [gender: Feminine, animacy: Inanimate], like Стрелка;
    nom: "~~и", _;
    gen_: derived, _;
    dat: derived, _;
    acc: derived, _;
    ins: derived, _;
    prep: derived, _;
    ),
    // Гусёк: 83 words (мотылёк, хорёк, кошелёк, королёк, огонёк, уголёк). Like Умелец, except in 3 cells: nom sg, nom pl, gen pl.
    declension!("гусёк", 83, "~ё~", [gender: Masculine], like Умелец;
    stem gen_sg: "~ь~- like сходство";
    nom: "~ё~", "~ь~и";
    gen_: _, "~ь~ов";
    ),
    // Спальня: 80 words (лесопильня, спальня, читальня, колокольня, коптильня, наковальня). Like Люлька, except in 3 cells: dat pl, ins pl, prep pl.
    declension!("спальня", 80, "~ь~я", [gender: Feminine, animacy: Inanimate], like Люлька;
    stem lemma: "~ь~- like химия";
    stem gen_sg: "~ь~- like баня";
    dat: _, "~ь~ям";
    ins: _, "~ь~ями";
    prep: _, "~ь~ях";
    ),
    // Заведующий: 78 words (лесничий, рабочий, посторонний, нищий, военнослужащий, домашний). Like Русский.
    declension!("заведующий", 78, "~ий", [gender: Masculine, animacy: Animate], like Русский;
    stem gen_sg: "~- like заведующий";
    ),
    // Штрафной: 77 words (больной, голубой, часовой, золотой, вестовой, немой). Like Зелёный, except in 1 cell: nom sg.
    declension!("штрафной", 77, "~ой", [gender: Masculine], like Зелёный;
    nom: "~ой", _;
    ),
    // Достопримечательность: 75 words (лошадь, сельдь, мышь, свекровь, достопримечательность, моль). Like Склонность, except in 2 cells: acc sg, noun_second_case loc.
    declension!("достопримечательность", 75, "~ь", [gender: Feminine, animacy: Animate], like Склонность;
    acc: "~ь", _;
    noun_second_case: _, derived;
    ),
    // Кулички: 74 words (сумерки, бачки, шашки, кусачки, детишки, корточки). Like Нападки, except in 1 cell: gen pl.
    declension!("кулички", 74, "~~и", like Нападки;
    gen_: _, "~е~";
    ),
    // Ядро: 60 words (брашно, говно, деревцо, ядро, масло, вёдро). Like Молочко, except in 1 cell: nom pl.
    declension!("ядро", 60, "~~о", [gender: Neuter, animacy: Inanimate], like Молочко;
    nom: _, "~~а";
    ),
    // Месяц: 56 words (месяц, принц, кварц, плац, полумесяц, поц). Like Приём, except in 1 cell: ins sg.
    declension!("месяц", 56, "~", [gender: Masculine], like Приём;
    stem pl: "~- like агнец";
    ins: "~ем", _;
    ),
    // Внучонок: 55 words (медвежонок, индюшонок, внучонок, волчонок, мышонок, батрачонок).
    declension!("внучонок", 55, "~онок", [gender: Masculine, animacy: Animate];
    stem pl: "~ат- like сходство";
    stem gen_sg: "~онк- like сходство";
    nom: "~онок", _;
    ),
    // Раз: 52 words (солдат, цыган, раз, гусар, вольт, погон). Like Приём, except in 2 cells: gen pl, noun_second_case loc.
    declension!("раз", 52, "~", [gender: Masculine], like Приём;
    gen_: _, "~";
    noun_second_case: _, derived;
    ),
    // Свеча: 50 words (левша, ханжа, вожжа, свеча, саранча, лапша). Like Полнота.
    declension!("свеча", 50, "~а", like Полнота;
    stem pl: "~- like товарищ";
    stem gen_sg: "~- like стрелка";
    ),
    // Недра: 47 words (ребята, врата, дрова, уста, внучата, правнучата). Like Латы, except in 1 cell: nom sg.
    declension!("недра", 47, "~а", like Латы;
    stem pl: "~- like сходство";
    nom: "~а", _;
    ),
    // Каракуля: 41 words (постеля, дядя, доля, сводня, пеня, марля). Like Баня.
    declension!("каракуля", 41, "~я", like Баня;
    stem pl: "~- like склонность";
    ),
    // Котище: 39 words (дружище, когтище, волчище, хуище, козлище, третье). Like Товарищ with `` after each pattern (`е` after ~), except in 1 cell: gen pl.
    declension!("котище", 39, "~е", [gender: Masculine], like Товарищ with "", "е" after "~";
    gen_: _, "~";
    ),
    // Делёж: 36 words (падёж, пиздёж, чертёж, грабёж, платёж, мухлёж).
    declension!("делёж", 36, "~ё~", [gender: Masculine, animacy: Inanimate];
    stem pl: "~е~- like товарищ";
    stem gen_sg: "~е~- like сходство";
    nom: "~ё~", _;
    ),
    // Съезжая: 33 words (прихожая, телеведущая, съезжая, купчая, рабочая, ведущая). Like Русский, except in 2 cells: nom sg, acc sg.
    declension!("съезжая", 33, "~ая", [gender: Feminine], like Русский;
    stem gen_sg: "~е- like накладная";
    nom: "~ая", _;
    acc: "~ую", _;
    ),
    // Горючее: 32 words (настоящее, будущее, горючее, грядущее, прочее, болеутоляющее). Like Заведующий, except in 1 cell: nom sg.
    declension!("горючее", 32, "~ее", [gender: Neuter, animacy: Inanimate], like Заведующий;
    nom: "~ее", _;
    ),
    // Кешью: 31 words (дитя, порося, кешью, чапаев, гэта, мюсли). Like Разок, except in 2 cells: acc sg, acc pl.
    declension!("кешью", 31, "~", like Разок;
    acc: "~", "~";
    ),
    // Дрязги: 30 words (брюки, ладоши, лыжи, вериги, пики, брызги). Like Свеча, except in 3 cells: nom sg, gen pl, ins sg.
    declension!("дрязги", 30, "~и", [animacy: Inanimate], like Свеча;
    nom: "~и", _;
    gen_: _, "~";
    ins: "~ой", _;
    ),
    // Бой: 29 words (хуй, бой, рой, слой, край, буй). Like Змей, except in 2 cells: gen pl, noun_second_case loc.
    declension!("бой", 29, "~й", [gender: Masculine], like Змей;
    gen_: _, "~ёв";
    noun_second_case: _, "~е";
    ),
    // Шов: 29 words (рот, свёкор, лоб, сон, хохол, угол). Like Щиток.
    declension!("шов", 29, "~о~", [gender: Masculine], like Щиток;
    stem pl: "~~- like приём";
    ),
    // Статья: 28 words (семья, ладья, статья, судья, скамья, голья). Like Сватья, except in 1 cell: gen pl.
    declension!("статья", 28, "~ья", like Сватья;
    stem gen_sg: "~ь- like заря";
    gen_: _, "~ей";
    ),
    // Егерь: 27 words (учитель, якорь, флигель, лагерь, тополь, соболь). Like Медведь, except in 1 cell: nom pl.
    declension!("егерь", 27, "~ь", [gender: Masculine], like Медведь;
    nom: _, "~я";
    ),
    // Верея: 27 words (змея, колея, чешуя, швея, струя, алия). Like Батарея.
    declension!("верея", 27, "~я", [gender: Feminine], like Батарея;
    stem gen_sg: "~- like заря";
    ),
    // Деревня: 26 words (торговля, сабля, капля, туфля, чапля, цапля). Like Подворотня, except in 1 cell: gen pl.
    declension!("деревня", 26, "~~я", [gender: Feminine], like Подворотня;
    gen_: _, "~е~ь";
    ),
    // Член: 25 words (клон, тип, член, кат, кекс, бас). Like Приём, except in 2 cells: acc sg, noun_second_case loc.
    declension!("член", 25, "~", [gender: Masculine, animacy: Inanimate], like Приём;
    stem pl: "~- like член";
    acc: "~а|~", _;
    noun_second_case: _, derived;
    ),
    // Акцентировка: 24 words (скоблянка, связистка, отклейка, самосброска, авторка, вшивка). Like Свеча, except in 1 cell: gen pl.
    declension!("акцентировка", 24, "~а", [gender: Feminine], like Свеча;
    gen_: _, "~а";
    ),
    // Звезда: 24 words (звезда, пчела, жена, сестра, медсестра, береста).
    declension!("звезда", 24, "~е~а", [gender: Feminine];
    stem lemma: "~е~- like полнота";
    stem pl: "~ё~- like полнота";
    stem gen_sg: "~е~- like полнота";
    ),
    // Помочь: 23 words (тушь, пустошь, роскошь, ретушь, плешь, чушь). Like Склонность.
    declension!("помочь", 23, "~ь", [gender: Feminine, animacy: Inanimate], like Склонность;
    stem pl: "~- like товарищ";
    ),
    // Голец: 23 words (лев, телец, стрелец, жилец, делец, малец). Like Умелец.
    declension!("голец", 23, "~е~", [gender: Masculine], like Умелец;
    stem pl: "~ь~- like приём";
    stem gen_sg: "~ь~- like сходство";
    ),
    // Божество: 22 words (существо, божество, чадо, чмо, падло, хуйло). Like Глаз with `` after each pattern (`о` after ~), except in 2 cells: gen pl, acc sg.
    declension!("божество", 22, "~о", [gender: Neuter, animacy: Animate], like Глаз with "", "о" after "~";
    gen_: _, "~";
    acc: "~о", _;
    ),
    // Костёр: 20 words (пёс, козёл, орёл, овёс, осёл, костёр). Like Отец, except in 1 cell: nom sg.
    declension!("костёр", 20, "~ё~", [gender: Masculine], like Отец;
    nom: "~ё~", _;
    ),
    // Тельце: 20 words (болотце, тельце, коленце, ведёрце, весельце, дульце). Like Агнец, except in 2 cells: nom sg, nom pl.
    declension!("тельце", 20, "~~е", [gender: Neuter, animacy: Inanimate], like Агнец;
    nom: "~~е", "~~а";
    ),
    // Ребро: 20 words (сребро, ведро, ребро, весло, зерно, бедро).
    declension!("ребро", 20, "~е~~о", [gender: Neuter, animacy: Inanimate];
    stem gen_sg: "~е~~- like сходство";
    nom: "~е~~о", "~ё~~а";
    gen_: _, "~ё~е~";
    dat: _, "~ё~~ам";
    ins: _, "~ё~~ами";
    prep: _, "~ё~~ах";
    ),
    // Деньги: 19 words (деньги, четвереньки, грабельки, хахоньки, ахоньки, ясельки). Like Кулички, except in 5 cells: nom sg, nom pl, dat pl, ins pl, prep pl.
    declension!("деньги", 19, "~ь~и", [gender: Feminine, animacy: Inanimate], like Кулички;
    nom: "~ь~и", "~ь~и";
    dat: _, "~ь~ам";
    ins: _, "~ь~ами";
    prep: _, "~ь~ах";
    ),
    // Сенцы: 19 words (японцы, плоскогубцы, плоскозубцы, шлёпанцы, сланцы, святцы). Like Счёты.
    declension!("сенцы", 19, "~ы", [gender: Masculine], like Счёты;
    stem pl: "~- like агнец";
    ),
    // Маракуйя: 19 words (аллилуйя, секвойя, паранойя, пирайя, майя, райя). Like Баня, except in 1 cell: gen pl.
    declension!("маракуйя", 19, "~я", [gender: Feminine], like Баня;
    gen_: _, "~";
    ),
    // Устье: 18 words (платье, устье, подмастерье, подполье, уголье, отребье). Like Скопление, except in 1 cell: noun_second_case part.
    declension!("устье", 18, "~е", like Скопление;
    stem pl: "~- like устье";
    stem gen_sg: "~- like медведь";
    noun_second_case: derived, _;
    ),
    // Клин: 18 words (брат, лист, муж, клин, стул, струп). Like Приём.
    declension!("клин", 18, "~", [gender: Masculine], like Приём;
    stem pl: "~ь- like устье";
    ),
    // Меринос: 17 words (квакер, чернорубашечник, виолончелист, солитер, кастрат, бахмат). Like Член, except in 1 cell: acc sg.
    declension!("меринос", 17, "~", [gender: Masculine], like Член;
    stem pl: "~- like меринос";
    acc: "~", _;
    ),
    // Кокцинеллида: 16 words (ебала, венецианка, ламиина, иссида, кокцинеллида, алеохарина). Like Полнота.
    declension!("кокцинеллида", 16, "~а", [animacy: Animate], like Полнота;
    stem pl: "~- like кокцинеллида";
    ),
    // Детище: 16 words (чудовище, чудище, детище, уёбище, страшилище, долбоёбище). Like Товарищ with `` after each pattern (`е` after ~), except in 3 cells: nom pl, gen pl, acc sg.
    declension!("детище", 16, "~е", [animacy: Animate], like Товарищ with "", "е" after "~";
    nom: _, "~а";
    gen_: _, "~";
    acc: "~е", _;
    ),
    // Крыло: 16 words (дерево, крыло, сено, авиазвено, звено, шило). Like Клин with `` after each pattern (`о` after ~), except in 1 cell: noun_second_case loc.
    declension!("крыло", 16, "~о", [gender: Neuter, animacy: Inanimate], like Клин with "", "о" after "~";
    noun_second_case: _, derived;
    ),
    // Побои: 15 words (обои, побои, помои, прелиминарии, покои, фотообои). Like Ясли, except in 1 cell: gen pl.
    declension!("побои", 15, "~и", [gender: Masculine], like Ясли;
    gen_: _, "~ев";
    ),
    // Колёсико: 15 words (колёсико, древко, очко, брюшко, пивко, воронко). Like Ключ with `` after each pattern (`о` after ~), except in 1 cell: gen pl.
    declension!("колёсико", 15, "~о", like Ключ with "", "о" after "~";
    gen_: _, "~ов";
    ),
    // Анкара: 15 words (ковурма, дисна, полумгла, мста, ангара, анкара). Like Полнота, except in 1 cell: gen pl.
    declension!("анкара", 15, "~а", [gender: Feminine], like Полнота;
    gen_: _, "~а";
    ),
    // Дух: 14 words (северо-восток, юго-восток, лопух, пыжовник, гулявник, ужовник). Like Приём, except in 1 cell: nom pl.
    declension!("дух", 14, "~", [gender: Masculine], like Приём;
    nom: _, "~и";
    ),
    // День: 14 words (день, ремень, пень, кремень, плетень, трудодень). Like Камень, except in 2 cells: ins sg, noun_second_case loc.
    declension!("день", 14, "~е~ь", [gender: Masculine], like Камень;
    ins: "~~ём", _;
    noun_second_case: _, "~~ю";
    ),
    // Зло: 14 words (окно, зло, сукно, волокно, жалко, тягло). Like Ядро, except in 1 cell: gen pl.
    declension!("зло", 14, "~~о", [gender: Neuter, animacy: Inanimate], like Ядро;
    gen_: _, "~о~";
    ),
    // Бойня: 14 words (кофейня, бойня, водогрейня, двойня, маслобойня, мясохладобойня). Like Двойка, except in 3 cells: dat pl, ins pl, prep pl.
    declension!("бойня", 14, "~й~я", [gender: Feminine, animacy: Inanimate], like Двойка;
    stem lemma: "~й~- like химия";
    stem gen_sg: "~й~- like баня";
    dat: _, "~й~ям";
    ins: _, "~й~ями";
    prep: _, "~й~ях";
    ),
    // Ручеёк: 14 words (паёк, ручеёк, кофеёк, буёк, бортпаёк, доппаёк). Like Аниец, except in 3 cells: nom sg, nom pl, gen pl.
    declension!("ручеёк", 14, "~ё~", [gender: Masculine], like Аниец;
    stem gen_sg: "~й~- like сходство";
    nom: "~ё~", "~й~и";
    gen_: _, "~й~ов";
    ),
    // Губоцветные: 13 words (вересковые, водяниковые, верескоцветные, буковые, букоцветные, мальпигиевые).
    declension!("губоцветные", 13, "~е", [gender: Feminine, animacy: Inanimate];
    nom: "~е", _;
    gen_: "~х", _;
    dat: "~м", _;
    ins: "~ми", _;
    prep: "~х", _;
    ),
    // Котёночек: 13 words (цыплёночек, котёночек, жеребёночек, козлёночек, утёночек, ягнёночек).
    declension!("котёночек", 13, "~ёноче~", [gender: Masculine];
    stem gen_sg: "~ёноч~- like сходство";
    nom: "~ёноче~", "~ят~и";
    gen_: _, "~ято~";
    dat: _, "~ят~ам";
    ins: _, "~ят~ами";
    prep: _, "~ят~ах";
    ),
    // Плюхино: 13 words (мотовство, плюхино, плюхново, шереметьево, карабаново, балабаново).
    declension!("плюхино", 13, "~о", [gender: Neuter, animacy: Inanimate];
    nom: "~о", "~а|~о";
    gen_: "~а|~о", "~о";
    dat: "~у|~о", "~ам|~о";
    ins: "~ом|~о", "~ами|~о";
    prep: "~е|~о", "~ах|~о";
    ),
    // Сердце: 12 words (сердце, деревце, полотенце, блюдце, оконце, волоконце). Like Тельце, except in 1 cell: gen pl.
    declension!("сердце", 12, "~~е", [gender: Neuter, animacy: Inanimate], like Тельце;
    gen_: _, "~е~";
    ),
    // Фекалии: 12 words (химикалии, фекалии, авиалинии, гениталии, сатурналии, реалии). Like Ясли, except in 1 cell: gen pl.
    declension!("фекалии", 12, "~и", [gender: Feminine], like Ясли;
    gen_: _, "~й";
    ),
    // Кольцо: 12 words (письмо, дерьмо, кольцо, крыльцо, сельцо, автокольцо). Like Гусёк, except in 3 cells: nom sg, nom pl, gen pl.
    declension!("кольцо", 12, "~ь~о", [gender: Neuter, animacy: Inanimate], like Гусёк;
    nom: "~ь~о", "~ь~а";
    gen_: _, "~е~";
    ),
    // Рыльце: 12 words (зеркальце, щупальце, дельце, рыльце, сальце, мыльце). Like Кольцо, except in 1 cell: nom sg.
    declension!("рыльце", 12, "~ь~е", [gender: Neuter, animacy: Inanimate], like Кольцо;
    stem gen_sg: "~ь~- like агнец";
    nom: "~ь~е", _;
    ),
    // Имя: 12 words (имя, время, знамя, бремя, вымя, пламя).
    declension!("имя", 12, "~я", [gender: Neuter, animacy: Inanimate];
    nom: "~я", "~ена";
    gen_: "~ени", "~ён";
    dat: "~ени", "~енам";
    ins: "~енем", "~енами";
    prep: "~ени", "~енах";
    ),
    // Усадьба: 12 words (тьма, сурьма, судьба, свадьба, тюрьма, усадьба). Like Люлька, except in 1 cell: nom pl.
    declension!("усадьба", 12, "~ь~а", [gender: Feminine, animacy: Inanimate], like Люлька;
    stem gen_sg: "~ь~- like полнота";
    nom: _, "~ь~ы";
    ),
    // Гнездо: 11 words (озеро, колесо, село, чело, гнездо, веретено). Like Делёж, except in 1 cell: nom sg.
    declension!("гнездо", 11, "~е~о", [gender: Neuter, animacy: Inanimate], like Делёж;
    stem pl: "~ё~- like сходство";
    nom: "~е~о", _;
    ),
    // Валенок: 11 words (ботинок, чулок, турок, валенок, глазок, зубок). Like Щиток, except in 2 cells: gen pl, noun_second_case loc.
    declension!("валенок", 11, "~о~", [gender: Masculine], like Щиток;
    gen_: _, "~о~";
    noun_second_case: _, derived;
    ),
    // Счёт: 11 words (мёд, счёт, шёлк, жёрнов, жёлоб, аэрожёлоб). Like Делёж, except in 7 cells: nom pl, gen sg, gen pl, dat sg, ins sg, prep sg, ….
    declension!("счёт", 11, "~ё~", [gender: Masculine, animacy: Inanimate], like Делёж;
    nom: _, "~е~а";
    gen_: "~ё~а", "~е~ов";
    dat: "~ё~у", _;
    ins: "~ё~ом", _;
    prep: "~ё~е", _;
    noun_second_case: _, "~е~у";
    ),
    // Прения: 11 words (прения, условия, переживания, усилия, воспоминания, взаимоотношения). Like Фекалии, except in 1 cell: nom sg.
    declension!("прения", 11, "~я", [gender: Neuter, animacy: Inanimate], like Фекалии;
    stem pl: "~- like скопление";
    nom: "~я", _;
    ),
    // Кукла: 9 words (мгла, кукла, мошна, княжна, свёкла, свекла). Like Гривна, except in 1 cell: gen pl.
    declension!("кукла", 9, "~~а", like Гривна;
    gen_: _, "~о~";
    ),
    // Перешеек: 9 words (перешеек, закраек, зашеек, опоек, отроек, ошеек). Like Ручеёк, except in 1 cell: nom sg.
    declension!("перешеек", 9, "~е~", [gender: Masculine], like Ручеёк;
    nom: "~е~", _;
    ),
    // Объедья: 9 words (лохмотья, объедья, брусья, коренья, стручья, надкрылья). Like Прения.
    declension!("объедья", 9, "~я", [animacy: Inanimate], like Прения;
    stem pl: "~- like устье";
    ),
    // Череда: 9 words (щека, середа, железа, слеза, пелена, череда). Like Звезда, except in 4 cells: nom pl, dat pl, ins pl, prep pl.
    declension!("череда", 9, "~е~а", [gender: Feminine], like Звезда;
    nom: _, "~е~ы";
    dat: _, "~е~ам";
    ins: _, "~е~ами";
    prep: _, "~е~ах";
    ),
    // Горе: 8 words (море, горе, поле, перекати-поле, муде, биополе). Like Егерь, except in 1 cell: nom sg.
    declension!("горе", 8, "~е", [gender: Neuter, animacy: Inanimate], like Егерь;
    nom: "~е", _;
    ),
    // Плечо: 8 words (яблоко, молоко, млеко, веко, плечо, брюхо). Like Ключ with `` after each pattern (`о` after ~), except in 1 cell: gen pl.
    declension!("плечо", 8, "~о", [animacy: Inanimate], like Ключ with "", "о" after "~";
    gen_: _, "~";
    ),
    // Мощи: 7 words (беруши, марши, кириши, осташи, ландыши, расшиши). Like Счёты, except in 1 cell: nom sg.
    declension!("мощи", 7, "~и", like Счёты;
    stem pl: "~- like товарищ";
    nom: "~и", _;
    ),
    // Лапоть: 7 words (локоть, дёготь, ноготь, уголь, коготь, лапоть). Like Камень, except in 1 cell: nom sg.
    declension!("лапоть", 7, "~о~ь", [gender: Masculine, animacy: Inanimate], like Камень;
    nom: "~о~ь", _;
    ),
    // Передняя: 7 words (передняя, преисподняя, ближняя, замужняя, незамужняя, несовершеннолетняя). Like Съезжая, except in 2 cells: nom sg, acc sg.
    declension!("передняя", 7, "~яя", [gender: Feminine], like Съезжая;
    nom: "~яя", _;
    acc: "~юю", _;
    ),
    // Стекло: 7 words (стекло, бронестекло, стегно, пекло, наностекло, оргстекло). Like Ребро, except in 1 cell: gen pl.
    declension!("стекло", 7, "~е~~о", [gender: Neuter, animacy: Inanimate], like Ребро;
    gen_: _, "~ё~о~";
    ),
    // Заём: 7 words (заём, наём, поднаём, перенаём, госзаём, сберзаём). Like Ручеёк.
    declension!("заём", 7, "~ё~", [gender: Masculine, animacy: Inanimate], like Ручеёк;
    stem pl: "~й~- like приём";
    ),
    // Весна: 7 words (десна, весна, метла, ветла, гидрометла, блесна). Like Ребро, except in 1 cell: nom pl.
    declension!("весна", 7, "~е~~а", [gender: Feminine, animacy: Inanimate], like Ребро;
    stem lemma: "~е~~- like полнота";
    stem gen_sg: "~е~~- like полнота";
    nom: _, "~ё~~ы";
    ),
    // Калашников: 7 words (калашников, топтыгин, обещалкин, сердечкин, собакин, вертов). Like Зелёный, except in 5 cells: nom sg, nom pl, gen sg, dat sg, prep sg.
    declension!("калашников", 7, "~", [gender: Masculine], like Зелёный;
    nom: "~", "~ы";
    gen_: "~а", _;
    dat: "~у", _;
    prep: "~е", _;
    ),
    // Дитё: 7 words (мумиё, дитё, хулиганьё, гадьё, мудачьё, татарьё). Like Червь, except in 1 cell: nom pl.
    declension!("дитё", 7, "~ё", like Червь;
    stem lemma: "~ё- like второе";
    nom: _, "~я";
    ),
    // Любовь: 7 words (церковь, рожь, вошь, ложь, любовь, нелюбовь). Like Лапоть, except in 4 cells: gen sg, dat sg, ins sg, prep sg.
    declension!("любовь", 7, "~о~ь", [gender: Feminine], like Лапоть;
    gen_: "~~и", _;
    dat: "~~и", _;
    ins: "~о~ью", _;
    prep: "~~и", _;
    ),
    // Выдача: 7 words (тёща, пища, гуща, роща, толща, чаща). Like Шоколадница, except in 1 cell: nom pl.
    declension!("выдача", 7, "~а", [gender: Feminine], like Шоколадница;
    stem gen_sg: "~- like баня";
    nom: _, "~и";
    ),
    // Млекопитающее: 7 words (млекопитающее, окружающее, обезболивающее, дальнейшее, иглокожее, кишечнодышащее). Like Горючее, except in 1 cell: acc sg.
    declension!("млекопитающее", 7, "~ее", [gender: Neuter], like Горючее;
    acc: "~ее", _;
    ),
    // Сиверко: 6 words (ведёрко, сиверко, железко, одеялко, морозко, болотко). Like Молочко, except in 1 cell: gen pl.
    declension!("сиверко", 6, "~~о", like Молочко;
    gen_: _, "~о~";
    ),
    // Осётр: 6 words (ксёндз, осётр, черёд, перёд, клёст, пётр). Like Делёж.
    declension!("осётр", 6, "~ё~", [gender: Masculine], like Делёж;
    stem pl: "~е~- like приём";
    ),
    // Юноша: 6 words (юноша, чукча, раджа, обжа, корча, магараджа). Like Свеча.
    declension!("юноша", 6, "~а", like Свеча;
    stem gen_sg: "~- like баня";
    ),
    // Чечётка: 6 words (чечётка, метёлка, кержанка, разведёнка, скалолазка, удмуртка). Like Стрелка, except in 1 cell: acc pl.
    declension!("чечётка", 6, "~~а", [gender: Feminine, animacy: Inanimate], like Стрелка;
    acc: _, "~о~";
    ),
    // Полгода: 6 words (полчаса, полгода, полметра, полмиллиона, полкилометра, полвзвода).
    declension!("полгода", 6, "~~а", [animacy: Inanimate];
    stem pl: "~у~- like приём";
    stem gen_sg: "~у~- like сходство";
    nom: "~~а", _;
    ),
    // Герц: 6 words (герц, килогерц, мегагерц, миллигерц, кольбец, колбец). Like Раз.
    declension!("герц", 6, "~", [gender: Masculine, animacy: Inanimate], like Раз;
    stem gen_sg: "~- like агнец";
    ),
    // Зеленя: 6 words (зеленя, ебеня, труселя, прохоря, чигиря, уборя). Like Прения, except in 1 cell: gen pl.
    declension!("зеленя", 6, "~я", [gender: Masculine, animacy: Inanimate], like Прения;
    gen_: _, "~ей";
    ),
    // Исайя: 6 words (исайя, хориоидея, заурея, стеаторея, ципрея, персея). Like Батарея, except in 1 cell: acc pl.
    declension!("исайя", 6, "~я", like Батарея;
    acc: _, "~й";
    ),
    // Огонь: 5 words (огонь, угорь, ломоть, артогонь, стоп-огонь). Like Лапоть, except in 1 cell: ins sg.
    declension!("огонь", 5, "~о~ь", [gender: Masculine], like Лапоть;
    ins: "~~ём", _;
    ),
    // Кухня: 5 words (кухня, куфня, кормокухня, авиакухня, автокухня). Like Подворотня, except in 1 cell: gen pl.
    declension!("кухня", 5, "~~я", [gender: Feminine, animacy: Inanimate], like Подворотня;
    gen_: _, "~о~ь";
    ),
    // Боец: 5 words (боец, хуец, политбоец, гаец, экс-боец). Like Перешеек.
    declension!("боец", 5, "~е~", [gender: Masculine], like Перешеек;
    stem pl: "~й~- like приём";
    ),
    // Козлы: 5 words (ножны, бубны, козлы, люберцы, ливны). Like Кулички, except in 2 cells: nom sg, nom pl.
    declension!("козлы", 5, "~~ы", [gender: Feminine, animacy: Inanimate], like Кулички;
    nom: "~~ы", "~~ы";
    ),
    // Репей: 5 words (соловей, воробей, муравей, ручей, репей). Like Бельё, except in 3 cells: nom sg, nom pl, gen pl.
    declension!("репей", 5, "~ей", [gender: Masculine], like Бельё;
    nom: "~ей", "~ьи";
    gen_: _, "~ьёв";
    ),
    // Татарин: 5 words (болгарин, татарин, хазарин, угрин, долганин). Like Мещанин.
    declension!("татарин", 5, "~ин", [gender: Masculine, animacy: Animate], like Мещанин;
    stem pl: "~- like полнота";
    ),
    // Хозяин: 5 words (хозяин, домохозяин, квартирохозяин, сохозяин, судохозяин). Like Мещанин.
    declension!("хозяин", 5, "~ин", [gender: Masculine, animacy: Animate], like Мещанин;
    stem pl: "~ев- like сходство";
    ),
    // Ботиночек: 5 words (ботиночек, затылочек, катерочек, валеночек, чулочек). Like Барашек, except in 1 cell: gen pl.
    declension!("ботиночек", 5, "~е~", [gender: Masculine, animacy: Inanimate], like Барашек;
    gen_: _, "~е~";
    ),
    // Полкроны: 5 words (полкроны, полстраны, полшколы, ползалупы, полпланеты). Like Полгода, except in 5 cells: nom sg, gen sg, gen pl, dat sg, ins sg.
    declension!("полкроны", 5, "~~ы", like Полгода;
    nom: "~~ы", _;
    gen_: "~у~ы", "~у~";
    dat: "~у~е", _;
    ins: "~у~ой", _;
    ),
    // Семя: 4 words (темя, семя, стремя, льносемя). Like Имя, except in 1 cell: gen pl.
    declension!("семя", 4, "~я", [gender: Neuter, animacy: Inanimate], like Имя;
    gen_: _, "~ян";
    ),
    // Небо: 4 words (чудо, небо, древо, худо). Like Сходство.
    declension!("небо", 4, "~о", [gender: Neuter, animacy: Inanimate], like Сходство;
    stem pl: "~ес- like сходство";
    ),
    // Судно: 4 words (судно, агитсудно, авиасудно, фальшдно). Like Сходство, except in 2 cells: nom sg, gen pl.
    declension!("судно", 4, "~но", [gender: Neuter, animacy: Inanimate], like Сходство;
    stem gen_sg: "~н- like сходство";
    nom: "~но", _;
    gen_: _, "~ов";
    ),
    // Улей: 4 words (улей, жеребей, чирей, ирей). Like Репей, except in 2 cells: gen pl, noun_second_case part.
    declension!("улей", 4, "~ей", [gender: Masculine, animacy: Inanimate], like Репей;
    stem gen_sg: "~ь- like медведь";
    gen_: _, "~ьев";
    noun_second_case: derived, _;
    ),
    // Учащийся: 4 words (учащийся, трудящийся, вольноопределяющийся, праздношатающийся). Like Заведующий with `~` after each pattern.
    declension!("учащийся", 4, "~ий~", [gender: Masculine, animacy: Animate], like Заведующий with "~";
    ),
    // Лишай: 4 words (холуй, лишай, бугай, валуй). Like Змей, except in 2 cells: gen pl, ins sg.
    declension!("лишай", 4, "~й", [gender: Masculine], like Змей;
    gen_: _, "~ёв";
    ins: "~ём", _;
    ),
    // Капли: 4 words (грабли, капли, чапли, велотуфли). Like Нападки, except in 4 cells: gen pl, dat pl, ins pl, prep pl.
    declension!("капли", 4, "~~и", [gender: Feminine, animacy: Inanimate], like Нападки;
    gen_: _, "~е~ь";
    dat: _, "~~ям";
    ins: _, "~~ями";
    prep: _, "~~ях";
    ),
    // Пресмыкающееся: 4 words (пресмыкающееся, случившееся, сбывшееся, несбывшееся). Like Млекопитающее with `~` after each pattern.
    declension!("пресмыкающееся", 4, "~ее~", [gender: Neuter], like Млекопитающее with "~";
    ),
    // Остриё: 4 words (остриё, бытиё, востриё, лезвеё). Like Дитё, except in 1 cell: acc sg.
    declension!("остриё", 4, "~ё", [gender: Neuter, animacy: Inanimate], like Дитё;
    stem pl: "~- like остриё";
    acc: derived, _;
    ),
    // Ничья: 4 words (ничья, третья, девичья, моя). Like Съезжая, except in 1 cell: nom pl.
    declension!("ничья", 4, "~я", [gender: Feminine], like Съезжая;
    stem lemma: "~- like химия";
    nom: _, "~и";
    ),
    // Яйки: 4 words (обойки, валуйки, яйки, прощайки). Like Кулички, except in 5 cells: nom sg, nom pl, dat pl, ins pl, prep pl.
    declension!("яйки", 4, "~й~и", [animacy: Inanimate], like Кулички;
    nom: "~й~и", "~й~и";
    dat: _, "~й~ам";
    ins: _, "~й~ами";
    prep: _, "~й~ах";
    ),
    // Торока: 4 words (торока, потроха, холода, севера). Like Недра, except in 1 cell: gen pl.
    declension!("торока", 4, "~а", [gender: Masculine, animacy: Inanimate], like Недра;
    gen_: _, "~ов";
    ),
    // Сынуля: 4 words (сынуля, саня, меля, игруля). Like Баня.
    declension!("сынуля", 4, "~я", [gender: Masculine, animacy: Animate], like Баня;
    stem pl: "~- like сынуля";
    ),
    // Карло: 4 words (ракло, шарыпово, запевало, карло). Like Раз with `` after each pattern (`о` after ~), except in 1 cell: gen pl.
    declension!("карло", 4, "~о", like Раз with "", "о" after "~";
    gen_: _, "~";
    ),
    // Дитятко: 4 words (дитятко, старичонко, золотко, мужичонко). Like Сиверко, except in 1 cell: acc sg.
    declension!("дитятко", 4, "~~о", [animacy: Animate], like Сиверко;
    acc: "~~о", _;
    ),
    // Тиса: 4 words (шила, тиса, драва, пуста). Like Недра, except in 3 cells: dat pl, ins pl, prep pl.
    declension!("тиса", 4, "~а", [gender: Feminine], like Недра;
    dat: _, "~а";
    ins: _, "~а";
    prep: _, "~а";
    ),
    // Тамада: 4 words (тамада, фавела, яга, нигга). Like Полнота, except in 1 cell: acc pl.
    declension!("тамада", 4, "~а", like Полнота;
    acc: _, "~";
    ),
    // Глаз: 3 words (глаз, телеглаз, киноглаз). Like Сходство, except in 1 cell: nom sg.
    declension!("глаз", 3, "~", [gender: Masculine, animacy: Inanimate], like Сходство;
    nom: "~", _;
    ),
    // Земля: 3 words (земля, петля, полупетля). Like Деревня.
    declension!("земля", 3, "~~я", [gender: Feminine, animacy: Inanimate], like Деревня;
    stem gen_sg: "~~- like заря";
    ),
    // Мать: 3 words (дочь, мать, яжмать).
    declension!("мать", 3, "~ь", [gender: Feminine, animacy: Animate];
    stem lemma: "~ь- like второе";
    stem pl: "~ер- like склонность";
    gen_: "~ери", _;
    dat: "~ери", _;
    ins: "~ерью", _;
    prep: "~ери", _;
    ),
    // Путь: 3 words (путь, автопуть, севморпуть). Like Склонность, except in 2 cells: ins sg, noun_second_case loc.
    declension!("путь", 3, "~ь", [gender: Masculine, animacy: Inanimate], like Склонность;
    ins: "~ём", _;
    noun_second_case: _, derived;
    ),
    // Что: 3 words (что, ничто, кое-что).
    declension!("что", 3, "~то", [gender: Neuter];
    nom: "~то", "~то";
    gen_: "~его", "~его";
    dat: "~ему", "~ему";
    ins: "~ем", "~ем";
    prep: "~ём", _;
    ),
    // Лёд: 3 words (лёд, лён, снеголёд). Like Гусёк, except in 1 cell: noun_second_case part.
    declension!("лёд", 3, "~ё~", [gender: Masculine, animacy: Inanimate], like Гусёк;
    stem pl: "~ь~- like приём";
    stem gen_sg: "~ь~- like приём";
    noun_second_case: derived, _;
    ),
    // Сколько: 3 words (сколько, столько, несколько). Like Домашние, except in 6 cells: nom sg, nom pl, gen pl, dat pl, ins pl, prep pl.
    declension!("сколько", 3, "~о", like Домашние;
    nom: "~о", "~о";
    gen_: _, "~их|~их";
    dat: _, "~им|~им";
    ins: _, "~ими|~ими";
    prep: _, "~их|~их";
    ),
    // Князь: 3 words (зять, деверь, князь). Like Медведь.
    declension!("князь", 3, "~ь", [gender: Masculine, animacy: Animate], like Медведь;
    stem pl: "~- like жнивьё";
    ),
    // Кто: 3 words (кто, кое-кто, никто). Like Что, except in 6 cells: gen sg, gen pl, dat sg, dat pl, prep sg, prep pl.
    declension!("кто", 3, "~то", [gender: Masculine], like Что;
    gen_: "~ого", "~ого";
    dat: "~ому", "~ому";
    prep: "~ом", "~ом";
    ),
    // Дрянь: 3 words (смерть, дрянь, мразь). Like Склонность, except in 1 cell: noun_second_case loc.
    declension!("дрянь", 3, "~ь", [gender: Feminine, animacy: Inanimate], like Склонность;
    stem pl: "~- like дрянь";
    noun_second_case: _, derived;
    ),
    // Епитимья: 3 words (ектенья, паремья, епитимья). Like Сватья.
    declension!("епитимья", 3, "~ья", [gender: Feminine, animacy: Inanimate], like Сватья;
    stem gen_sg: "~ь- like заря";
    ),
    // Дверца: 3 words (дверца, шпорца, мадерца). Like Гривна, except in 1 cell: ins sg.
    declension!("дверца", 3, "~~а", [gender: Feminine, animacy: Inanimate], like Гривна;
    ins: "~~ей|~~ею", _;
    ),
    // Получеловек: 3 words (получеловек, обезьяночеловек, первочеловек).
    declension!("получеловек", 3, "~че~овек", [gender: Masculine, animacy: Animate];
    stem pl: "~~юд- like получеловек";
    stem gen_sg: "~че~овек- like сходство";
    nom: "~че~овек", _;
    ),
    // Морячка: 3 words (морячка, рыбачка, тестюшка). Like Дорожка, except in 1 cell: acc pl.
    declension!("морячка", 3, "~~а", [animacy: Animate], like Дорожка;
    acc: _, "~~и";
    ),
    // Бий: 3 words (бабай, бабий, бий). Like Змей, except in 3 cells: acc sg, acc pl, prep sg.
    declension!("бий", 3, "~й", [gender: Masculine, animacy: Animate], like Змей;
    acc: "~й", "~и";
    prep: "~и|~е", _;
    ),
    // Оладий: 1 word (жеребий). Like Улей, except in 1 cell: nom sg.
    declension!("оладий", 1, "~ий", like Улей;
    nom: "~ий", _;
    ),
    // Проводины: 1 word (проводины). Like Мощи with `` after each pattern (`ны` after и), except in 3 cells: nom pl, gen pl, ins pl.
    declension!("проводины", 1, "~ины", like Мощи with "", "ны" after "и";
    nom: _, "~ы";
    gen_: _, "~ов";
    ins: _, "~ами";
    ),
];
