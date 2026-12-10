//! The conjugations, commonest first, each named after a word that follows it.
//!
//! A pattern is the form with `~` where the stem goes (`~ть`, `играть`: the stem and `ть`). A stem in two pieces (`~ть~я`, `набираться`) has
//! letters between them that other forms may drop or change.
//! Alternatives are separated by `|`, the usual one first. A `ˇ` ends
//! the patterns of a conjugation whose stems alternate: the laws in `laws.rs`
//! for alternating stems change them (`~атьˇ`: `завибрировать`).

use flexion::Paradigm;

/// Writes one conjugation: the word it is named after, how many words follow it,
/// the lemma's pattern, its words' inherent features (if they share them),
/// the conjugation it is like (if any), the stem slots it states with a stem and an
/// ending table
/// (`stem non_past_1_sg: \"~- like играть\"`: the slot's cells are `играть`'s table's patterns
/// with `~` for their `~`) (see `stems.rs`), then a row of patterns per line
/// (`derived`: the form comes from another cell's, see `relations.rs`; `_`,
/// or a row left out: the form is its stem slot's, or the conjugation's it is
/// like, or, in a conjugation like no other, derived):
/// `infinitive`
/// `non_past_1` (sg, pl)
/// `non_past_2` (sg, pl)
/// `non_past_3` (sg, pl)
/// `past` (m, f, n, pl)
/// `imperative` (sg, pl)
/// `participle` (pres.act, past.act, pres.pass, past.pass)
/// `gerund` (pres, past)
macro_rules! conjugation {
    ($name:literal, $words:literal, $lemma:literal $(, [$($f:ident: $v:ident),*])? $(, like $parent:ident $(as $view:ident)? $(with $affix:literal $(, $other:literal after $letters:literal)?)?)?;
     $(stem infinitive: $s0:tt;)?
     $(stem non_past_1_sg: $s1:tt;)?
     $(stem past: $s2:tt;)?
     $(infinitive: $c0:tt;)?
     $(non_past_1: $c1:tt, $c2:tt;)?
     $(non_past_2: $c3:tt, $c4:tt;)?
     $(non_past_3: $c5:tt, $c6:tt;)?
     $(past: $c7:tt, $c8:tt, $c9:tt, $c10:tt;)?
     $(imperative: $c11:tt, $c12:tt;)?
     $(participle: $c13:tt, $c14:tt, $c15:tt, $c16:tt;)?
     $(gerund: $c17:tt, $c18:tt;)?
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

/// What a conjugation adds after each pattern of the one it is like (`with "~ь", "~я" after "йлмть"`: `~ь`, or `~я`
/// where that pattern ends in `й`, `л`, `м`, `т`, `ь`).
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
    /// Like `играть`: 11,061 words.
    Играть,
    /// Like `набираться`: 7,870 words.
    Набираться,
    /// Like `вибрировать`: 3,654 words.
    Вибрировать,
    /// Like `стыковаться`: 2,100 words.
    Стыковаться,
    /// Like `ударить`: 1,944 words.
    Ударить,
    /// Like `палить`: 1,249 words.
    Палить,
    /// Like `числиться`: 1,106 words.
    Числиться,
    /// Like `раздуть`: 848 words.
    Раздуть,
    /// Like `рвануть`: 659 words.
    Рвануть,
    /// Like `выделить`: 625 words.
    Выделить,
    /// Like `усилиться`: 534 words.
    Усилиться,
    /// Like `тянуть`: 480 words.
    Тянуть,
    /// Like `обнажиться`: 476 words.
    Обнажиться,
    /// Like `любиться`: 434 words.
    Любиться,
    /// Like `обернуться`: 374 words.
    Обернуться,
    /// Like `завибрировать`: 344 words.
    Завибрировать,
    /// Like `обрушиться`: 331 words.
    Обрушиться,
    /// Like `восстановить`: 319 words.
    Восстановить,
    /// Like `разводить`: 294 words.
    Разводить,
    /// Like `долбить`: 294 words.
    Долбить,
    /// Like `расправиться`: 289 words.
    Расправиться,
    /// Like `хватить`: 279 words.
    Хватить,
    /// Like `представить`: 276 words.
    Представить,
    /// Like `расходиться`: 270 words.
    Расходиться,
    /// Like `закатиться`: 222 words.
    Закатиться,
    /// Like `тянуться`: 219 words.
    Тянуться,
    /// Like `залипнуть`: 198 words.
    Залипнуть,
    /// Like `сносить`: 175 words.
    Сносить,
    /// Like `стучать`: 167 words.
    Стучать,
    /// Like `распуститься`: 156 words.
    Распуститься,
    /// Like `отметить`: 142 words.
    Отметить,
    /// Like `защитить`: 141 words.
    Защитить,
    /// Like `носиться`: 130 words.
    Носиться,
    /// Like `забросить`: 119 words.
    Забросить,
    /// Like `засосать`: 115 words.
    Засосать,
    /// Like `топтать`: 115 words.
    Топтать,
    /// Like `встретиться`: 113 words.
    Встретиться,
    /// Like `перестроиться`: 106 words.
    Перестроиться,
    /// Like `развеять`: 105 words.
    Развеять,
    /// Like `показать`: 105 words.
    Показать,
    /// Like `прошипеть`: 102 words.
    Прошипеть,
    /// Like `трафить`: 101 words.
    Трафить,
    /// Like `держаться`: 97 words.
    Держаться,
    /// Like `сорваться`: 96 words.
    Сорваться,
    /// Like `наладиться`: 95 words.
    Наладиться,
    /// Like `вывозить`: 90 words.
    Вывозить,
    /// Like `переброситься`: 89 words.
    Переброситься,
    /// Like `перевернуть`: 88 words.
    Перевернуть,
    /// Like `елозить`: 87 words.
    Елозить,
    /// Like `подкинуть`: 86 words.
    Подкинуть,
    /// Like `зарядить`: 86 words.
    Зарядить,
    /// Like `наладить`: 81 words.
    Наладить,
    /// Like `отдавать`: 77 words.
    Отдавать,
    /// Like `выразиться`: 76 words.
    Выразиться,
    /// Like `коптить`: 75 words.
    Коптить,
    /// Like `развеяться`: 72 words.
    Развеяться,
    /// Like `забить`: 70 words.
    Забить,
    /// Like `станцевать`: 67 words.
    Станцевать,
    /// Like `стать`: 65 words.
    Стать,
    /// Like `стушеваться`: 65 words.
    Стушеваться,
    /// Like `сблизиться`: 64 words.
    Сблизиться,
    /// Like `зевать`: 63 words.
    Зевать,
    /// Like `насытить`: 62 words.
    Насытить,
    /// Like `отвоевать`: 60 words.
    Отвоевать,
    /// Like `возбудить`: 60 words.
    Возбудить,
    /// Like `бухтеть`: 59 words.
    Бухтеть,
    /// Like `обтечь`: 57 words.
    Обтечь,
    /// Like `дудеть`: 55 words.
    Дудеть,
    /// Like `виться`: 54 words.
    Виться,
    /// Like `сунуться`: 54 words.
    Сунуться,
    /// Like `раскрыться`: 54 words.
    Раскрыться,
    /// Like `заглохнуть`: 52 words.
    Заглохнуть,
    /// Like `отказаться`: 52 words.
    Отказаться,
    /// Like `колоть`: 52 words.
    Колоть,
    /// Like `чесаться`: 52 words.
    Чесаться,
    /// Like `влечься`: 49 words.
    Влечься,
    /// Like `ползти`: 49 words.
    Ползти,
    /// Like `сычевать`: 48 words.
    Сычевать,
    /// Like `отдаваться`: 48 words.
    Отдаваться,
    /// Like `пасть`: 47 words.
    Пасть,
    /// Like `убрать`: 47 words.
    Убрать,
    /// Like `разбить`: 44 words.
    Разбить,
    /// Like `отобразить`: 43 words.
    Отобразить,
    /// Like `глядеться`: 42 words.
    Глядеться,
    /// Like `снести`: 42 words.
    Снести,
    /// Like `клевать`: 42 words.
    Клевать,
    /// Like `сдать`: 41 words.
    Сдать,
    /// Like `колоться`: 41 words.
    Колоться,
    /// Like `отъехать`: 41 words.
    Отъехать,
    /// Like `топтаться`: 39 words.
    Топтаться,
    /// Like `открыть`: 39 words.
    Открыть,
    /// Like `сбиться`: 38 words.
    Сбиться,
    /// Like `выписать`: 37 words.
    Выписать,
    /// Like `искусить`: 37 words.
    Искусить,
    /// Like `помыть`: 36 words.
    Помыть,
    /// Like `развести`: 36 words.
    Развести,
    /// Like `обратиться`: 35 words.
    Обратиться,
    /// Like `отпустить`: 35 words.
    Отпустить,
    /// Like `расчесать`: 34 words.
    Расчесать,
    /// Like `возместить`: 33 words.
    Возместить,
    /// Like `загореться`: 33 words.
    Загореться,
    /// Like `щипать`: 31 words.
    Щипать,
    /// Like `сплести`: 31 words.
    Сплести,
    /// Like `отвоеваться`: 31 words.
    Отвоеваться,
    /// Like `трепаться`: 30 words.
    Трепаться,
    /// Like `обыскать`: 30 words.
    Обыскать,
    /// Like `сковать`: 29 words.
    Сковать,
    /// Like `резаться`: 29 words.
    Резаться,
    /// Like `трястись`: 29 words.
    Трястись,
    /// Like `просвистеть`: 29 words.
    Просвистеть,
    /// Like `завестись`: 27 words.
    Завестись,
    /// Like `обволочь`: 27 words.
    Обволочь,
    /// Like `насочинять`: 27 words.
    Насочинять,
    /// Like `набраться`: 26 words.
    Набраться,
    /// Like `плеваться`: 26 words.
    Плеваться,
    /// Like `стричься`: 26 words.
    Стричься,
    /// Like `распасться`: 26 words.
    Распасться,
    /// Like `плакать`: 25 words.
    Плакать,
    /// Like `зайти`: 25 words.
    Зайти,
    /// Like `меркнуть`: 24 words.
    Меркнуть,
    /// Like `разлететься`: 24 words.
    Разлететься,
    /// Like `упереться`: 24 words.
    Упереться,
    /// Like `заесть`: 23 words.
    Заесть,
    /// Like `грести`: 23 words.
    Грести,
    /// Like `терпеться`: 23 words.
    Терпеться,
    /// Like `почать`: 23 words.
    Почать,
    /// Like `затереть`: 23 words.
    Затереть,
    /// Like `ужиться`: 22 words.
    Ужиться,
    /// Like `вторгнуться`: 22 words.
    Вторгнуться,
    /// Like `наплыть`: 21 words.
    Наплыть,
    /// Like `просмотреть`: 21 words.
    Просмотреть,
    /// Like `гореть`: 20 words.
    Гореть,
    /// Like `отдаться`: 20 words.
    Отдаться,
    /// Like `расстаться`: 20 words.
    Расстаться,
    /// Like `унестись`: 20 words.
    Унестись,
    /// Like `грызть`: 20 words.
    Грызть,
    /// Like `взъебать`: 20 words.
    Взъебать,
    /// Like `дорасти`: 19 words.
    Дорасти,
    /// Like `отнять`: 19 words.
    Отнять,
    /// Like `забыть`: 19 words.
    Забыть,
    /// Like `лечь`: 19 words.
    Лечь,
    /// Like `зашибить`: 19 words.
    Зашибить,
    /// Like `понять`: 19 words.
    Понять,
    /// Like `домахаться`: 19 words.
    Домахаться,
    /// Like `плескаться`: 18 words.
    Плескаться,
    /// Like `жать`: 17 words.
    Жать,
    /// Like `въесться`: 17 words.
    Въесться,
    /// Like `лезть`: 17 words.
    Лезть,
    /// Like `вгрызться`: 17 words.
    Вгрызться,
    /// Like `выровнять`: 17 words.
    Выровнять,
    /// Like `трепать`: 17 words.
    Трепать,
    /// Like `трепетать`: 16 words.
    Трепетать,
    /// Like `разобрать`: 16 words.
    Разобрать,
    /// Like `пересидеть`: 16 words.
    Пересидеть,
    /// Like `насесть`: 15 words.
    Насесть,
    /// Like `устояться`: 15 words.
    Устояться,
    /// Like `смеяться`: 15 words.
    Смеяться,
    /// Like `загнать`: 15 words.
    Загнать,
    /// Like `помять`: 15 words.
    Помять,
    /// Like `гнить`: 15 words.
    Гнить,
    /// Like `зачесть`: 15 words.
    Зачесть,
    /// Like `стелить`: 15 words.
    Стелить,
    /// Like `перепеть`: 14 words.
    Перепеть,
    /// Like `везти`: 14 words.
    Везти,
    /// Like `сопрячь`: 14 words.
    Сопрячь,
    /// Like `заволочься`: 14 words.
    Заволочься,
    /// Like `молоться`: 14 words.
    Молоться,
    /// Like `сберечь`: 14 words.
    Сберечь,
    /// Like `стоять`: 14 words.
    Стоять,
    /// Like `глохнуть`: 14 words.
    Глохнуть,
    /// Like `просвистать`: 14 words.
    Просвистать,
    /// Like `обидеться`: 14 words.
    Обидеться,
    /// Like `молоть`: 13 words.
    Молоть,
    /// Like `прискакать`: 13 words.
    Прискакать,
    /// Like `сплестись`: 13 words.
    Сплестись,
    /// Like `нагореть`: 13 words.
    Нагореть,
    /// Like `заспать`: 13 words.
    Заспать,
    /// Like `тыкаться`: 13 words.
    Тыкаться,
    /// Like `отослать`: 13 words.
    Отослать,
    /// Like `дожить`: 13 words.
    Дожить,
    /// Like `прожечь`: 12 words.
    Прожечь,
    /// Like `подняться`: 12 words.
    Подняться,
    /// Like `брить`: 12 words.
    Брить,
    /// Like `уняться`: 12 words.
    Уняться,
    /// Like `подобраться`: 12 words.
    Подобраться,
    /// Like `засечь`: 12 words.
    Засечь,
    /// Like `постричь`: 12 words.
    Постричь,
    /// Like `бриться`: 12 words.
    Бриться,
    /// Like `сослаться`: 12 words.
    Сослаться,
    /// Like `мяться`: 12 words.
    Мяться,
    /// Like `спеться`: 12 words.
    Спеться,
    /// Like `свергнуться`: 12 words.
    Свергнуться,
    /// Like `стелиться`: 12 words.
    Стелиться,
    /// Like `отгрестись`: 12 words.
    Отгрестись,
    /// Like `видеть`: 12 words.
    Видеть,
    /// Like `изобрести`: 12 words.
    Изобрести,
    /// Like `вырвать`: 12 words.
    Вырвать,
    /// Like `поехать`: 11 words.
    Поехать,
    /// Like `стынуть`: 11 words.
    Стынуть,
    /// Like `ушибиться`: 11 words.
    Ушибиться,
    /// Like `морщить`: 11 words.
    Морщить,
    /// Like `жаться`: 11 words.
    Жаться,
    /// Like `стереться`: 11 words.
    Стереться,
    /// Like `столочь`: 11 words.
    Столочь,
    /// Like `зассать`: 11 words.
    Зассать,
    /// Like `зачесться`: 11 words.
    Зачесться,
    /// Like `нестись`: 10 words.
    Нестись,
    /// Like `гнаться`: 10 words.
    Гнаться,
    /// Like `назваться`: 10 words.
    Назваться,
    /// Like `избороздить`: 10 words.
    Избороздить,
    /// Like `пакоститься`: 10 words.
    Пакоститься,
    /// Like `свянуть`: 10 words.
    Свянуть,
    /// Like `жеваться`: 10 words.
    Жеваться,
    /// Like `вырваться`: 10 words.
    Вырваться,
    /// Like `расплескать`: 10 words.
    Расплескать,
    /// Like `забыться`: 9 words.
    Забыться,
    /// Like `застлать`: 9 words.
    Застлать,
    /// Like `остеречься`: 9 words.
    Остеречься,
    /// Like `зажечься`: 9 words.
    Зажечься,
    /// Like `мести`: 9 words.
    Мести,
    /// Like `выспаться`: 9 words.
    Выспаться,
    /// Like `сыпаться`: 9 words.
    Сыпаться,
    /// Like `услышать`: 9 words.
    Услышать,
    /// Like `стереть`: 8 words.
    Стереть,
    /// Like `разогнать`: 8 words.
    Разогнать,
    /// Like `размять`: 8 words.
    Размять,
    /// Like `столочься`: 8 words.
    Столочься,
    /// Like `разреветься`: 8 words.
    Разреветься,
    /// Like `выпариться`: 8 words.
    Выпариться,
    /// Like `отсвистеться`: 8 words.
    Отсвистеться,
    /// Like `угрестись`: 8 words.
    Угрестись,
    /// Like `обойтись`: 8 words.
    Обойтись,
    /// Like `разогнаться`: 8 words.
    Разогнаться,
    /// Like `выклевать`: 8 words.
    Выклевать,
    /// Like `стоить`: 7 words.
    Стоить,
    /// Like `потчевать`: 7 words.
    Потчевать,
    /// Like `выпить`: 7 words.
    Выпить,
    /// Like `нашептать`: 7 words.
    Нашептать,
    /// Like `закупорить`: 7 words.
    Закупорить,
    /// Like `смяться`: 7 words.
    Смяться,
    /// Like `осмеять`: 7 words.
    Осмеять,
    /// Like `залгаться`: 7 words.
    Залгаться,
    /// Like `процвесть`: 7 words.
    Процвесть,
    /// Like `произвести`: 7 words.
    Произвести,
    /// Like `поколебать`: 7 words.
    Поколебать,
    /// Like `измождать`: 7 words.
    Измождать,
    /// Like `стонать`: 6 words.
    Стонать,
    /// Like `достичь`: 6 words.
    Достичь,
    /// Like `разжечь`: 6 words.
    Разжечь,
    /// Like `вынести`: 6 words.
    Вынести,
    /// Like `прятаться`: 6 words.
    Прятаться,
    /// Like `сжаться`: 6 words.
    Сжаться,
    /// Like `реветь`: 6 words.
    Реветь,
    /// Like `соваться`: 6 words.
    Соваться,
    /// Like `выпасть`: 6 words.
    Выпасть,
    /// Like `исторгнуть`: 6 words.
    Исторгнуть,
    /// Like `налгать`: 6 words.
    Налгать,
    /// Like `исхлестаться`: 6 words.
    Исхлестаться,
    /// Like `насытиться`: 6 words.
    Насытиться,
    /// Like `грясти`: 6 words.
    Грясти,
    /// Like `обидеть`: 6 words.
    Обидеть,
    /// Like `замереть`: 6 words.
    Замереть,
    /// Like `мочься`: 6 words.
    Мочься,
    /// Like `проскочить`: 6 words.
    Проскочить,
    /// Like `захотеть`: 6 words.
    Захотеть,
    /// Like `хотеться`: 6 words.
    Хотеться,
    /// Like `висеть`: 5 words.
    Висеть,
    /// Like `морщиться`: 5 words.
    Морщиться,
    /// Like `отжать`: 5 words.
    Отжать,
    /// Like `измыслить`: 5 words.
    Измыслить,
    /// Like `выставиться`: 5 words.
    Выставиться,
    /// Like `выставить`: 5 words.
    Выставить,
    /// Like `изъять`: 5 words.
    Изъять,
    /// Like `выдвинуться`: 5 words.
    Выдвинуться,
    /// Like `хлестать`: 5 words.
    Хлестать,
    /// Like `плестись`: 5 words.
    Плестись,
    /// Like `рассесться`: 5 words.
    Рассесться,
    /// Like `обжечься`: 5 words.
    Обжечься,
    /// Like `волгнуть`: 5 words.
    Волгнуть,
    /// Like `стлаться`: 5 words.
    Стлаться,
    /// Like `распоясаться`: 5 words.
    Распоясаться,
    /// Like `ссаться`: 5 words.
    Ссаться,
    /// Like `срастись`: 5 words.
    Срастись,
    /// Like `выбрать`: 5 words.
    Выбрать,
    /// Like `выплести`: 5 words.
    Выплести,
    /// Like `блюстись`: 5 words.
    Блюстись,
    /// Like `помочь`: 5 words.
    Помочь,
    /// Like `пробежаться`: 5 words.
    Пробежаться,
    /// Like `пролежать`: 5 words.
    Пролежать,
    /// Like `изныть`: 4 words.
    Изныть,
    /// Like `служить`: 4 words.
    Служить,
    /// Like `принять`: 4 words.
    Принять,
    /// Like `высечь`: 4 words.
    Высечь,
    /// Like `напрячь`: 4 words.
    Напрячь,
    /// Like `выдвинуть`: 4 words.
    Выдвинуть,
    /// Like `разъехаться`: 4 words.
    Разъехаться,
    /// Like `вынестись`: 4 words.
    Вынестись,
    /// Like `истереть`: 4 words.
    Истереть,
    /// Like `зачертить`: 4 words.
    Зачертить,
    /// Like `вывиться`: 4 words.
    Вывиться,
    /// Like `трепетаться`: 4 words.
    Трепетаться,
    /// Like `растереться`: 4 words.
    Растереться,
    /// Like `выползти`: 4 words.
    Выползти,
    /// Like `доебсти`: 4 words.
    Доебсти,
    /// Like `изыти`: 4 words.
    Изыти,
    /// Like `высвободить`: 4 words.
    Высвободить,
    /// Like `вырасти`: 3 words.
    Вырасти,
    /// Like `начаться`: 3 words.
    Начаться,
    /// Like `выпереть`: 3 words.
    Выпереть,
    /// Like `опоясать`: 3 words.
    Опоясать,
    /// Like `вянуть`: 3 words.
    Вянуть,
    /// Like `заклясть`: 3 words.
    Заклясть,
    /// Like `клясться`: 3 words.
    Клясться,
    /// Like `приняться`: 3 words.
    Приняться,
    /// Like `вывести`: 3 words.
    Вывести,
    /// Like `выбраться`: 3 words.
    Выбраться,
    /// Like `счесть`: 3 words.
    Счесть,
    /// Like `внимать`: 3 words.
    Внимать,
    /// Like `обмереть`: 3 words.
    Обмереть,
    /// Like `понудить`: 3 words.
    Понудить,
    /// Like `одолеть`: 3 words.
    Одолеть,
    /// Like `отозвать`: 3 words.
    Отозвать,
    /// Like `помутить`: 3 words.
    Помутить,
    /// Like `выгрести`: 3 words.
    Выгрести,
    /// Like `приобрестись`: 3 words.
    Приобрестись,
    /// Like `уеть`: 3 words.
    Уеть,
    /// Like `поулечься`: 3 words.
    Поулечься,
    /// Like `осечься`: 3 words.
    Осечься,
    /// Like `наморщиться`: 3 words.
    Наморщиться,
    /// Like `чтиться`: 3 words.
    Чтиться,
    /// Like `взбресть`: 3 words.
    Взбресть,
    /// Like `выпечься`: 3 words.
    Выпечься,
    /// Like `выместись`: 3 words.
    Выместись,
    /// Like `убечь`: 3 words.
    Убечь,
    /// Like `изъяться`: 3 words.
    Изъяться,
    /// Like `испиться`: 3 words.
    Испиться,
    /// Like `позаводить`: 3 words.
    Позаводить,
    /// Like `закодить`: 3 words.
    Закодить,
    /// Like `харассить`: 3 words.
    Харассить,
    /// Like `рещи`: 1 word.
    Рещи,
}

impl Conjugation {
    /// Every conjugation, in order.
    pub const ALL: [Conjugation; 340] = [
        Conjugation::Играть,
        Conjugation::Набираться,
        Conjugation::Вибрировать,
        Conjugation::Стыковаться,
        Conjugation::Ударить,
        Conjugation::Палить,
        Conjugation::Числиться,
        Conjugation::Раздуть,
        Conjugation::Рвануть,
        Conjugation::Выделить,
        Conjugation::Усилиться,
        Conjugation::Тянуть,
        Conjugation::Обнажиться,
        Conjugation::Любиться,
        Conjugation::Обернуться,
        Conjugation::Завибрировать,
        Conjugation::Обрушиться,
        Conjugation::Восстановить,
        Conjugation::Разводить,
        Conjugation::Долбить,
        Conjugation::Расправиться,
        Conjugation::Хватить,
        Conjugation::Представить,
        Conjugation::Расходиться,
        Conjugation::Закатиться,
        Conjugation::Тянуться,
        Conjugation::Залипнуть,
        Conjugation::Сносить,
        Conjugation::Стучать,
        Conjugation::Распуститься,
        Conjugation::Отметить,
        Conjugation::Защитить,
        Conjugation::Носиться,
        Conjugation::Забросить,
        Conjugation::Засосать,
        Conjugation::Топтать,
        Conjugation::Встретиться,
        Conjugation::Перестроиться,
        Conjugation::Развеять,
        Conjugation::Показать,
        Conjugation::Прошипеть,
        Conjugation::Трафить,
        Conjugation::Держаться,
        Conjugation::Сорваться,
        Conjugation::Наладиться,
        Conjugation::Вывозить,
        Conjugation::Переброситься,
        Conjugation::Перевернуть,
        Conjugation::Елозить,
        Conjugation::Подкинуть,
        Conjugation::Зарядить,
        Conjugation::Наладить,
        Conjugation::Отдавать,
        Conjugation::Выразиться,
        Conjugation::Коптить,
        Conjugation::Развеяться,
        Conjugation::Забить,
        Conjugation::Станцевать,
        Conjugation::Стать,
        Conjugation::Стушеваться,
        Conjugation::Сблизиться,
        Conjugation::Зевать,
        Conjugation::Насытить,
        Conjugation::Отвоевать,
        Conjugation::Возбудить,
        Conjugation::Бухтеть,
        Conjugation::Обтечь,
        Conjugation::Дудеть,
        Conjugation::Виться,
        Conjugation::Сунуться,
        Conjugation::Раскрыться,
        Conjugation::Заглохнуть,
        Conjugation::Отказаться,
        Conjugation::Колоть,
        Conjugation::Чесаться,
        Conjugation::Влечься,
        Conjugation::Ползти,
        Conjugation::Сычевать,
        Conjugation::Отдаваться,
        Conjugation::Пасть,
        Conjugation::Убрать,
        Conjugation::Разбить,
        Conjugation::Отобразить,
        Conjugation::Глядеться,
        Conjugation::Снести,
        Conjugation::Клевать,
        Conjugation::Сдать,
        Conjugation::Колоться,
        Conjugation::Отъехать,
        Conjugation::Топтаться,
        Conjugation::Открыть,
        Conjugation::Сбиться,
        Conjugation::Выписать,
        Conjugation::Искусить,
        Conjugation::Помыть,
        Conjugation::Развести,
        Conjugation::Обратиться,
        Conjugation::Отпустить,
        Conjugation::Расчесать,
        Conjugation::Возместить,
        Conjugation::Загореться,
        Conjugation::Щипать,
        Conjugation::Сплести,
        Conjugation::Отвоеваться,
        Conjugation::Трепаться,
        Conjugation::Обыскать,
        Conjugation::Сковать,
        Conjugation::Резаться,
        Conjugation::Трястись,
        Conjugation::Просвистеть,
        Conjugation::Завестись,
        Conjugation::Обволочь,
        Conjugation::Насочинять,
        Conjugation::Набраться,
        Conjugation::Плеваться,
        Conjugation::Стричься,
        Conjugation::Распасться,
        Conjugation::Плакать,
        Conjugation::Зайти,
        Conjugation::Меркнуть,
        Conjugation::Разлететься,
        Conjugation::Упереться,
        Conjugation::Заесть,
        Conjugation::Грести,
        Conjugation::Терпеться,
        Conjugation::Почать,
        Conjugation::Затереть,
        Conjugation::Ужиться,
        Conjugation::Вторгнуться,
        Conjugation::Наплыть,
        Conjugation::Просмотреть,
        Conjugation::Гореть,
        Conjugation::Отдаться,
        Conjugation::Расстаться,
        Conjugation::Унестись,
        Conjugation::Грызть,
        Conjugation::Взъебать,
        Conjugation::Дорасти,
        Conjugation::Отнять,
        Conjugation::Забыть,
        Conjugation::Лечь,
        Conjugation::Зашибить,
        Conjugation::Понять,
        Conjugation::Домахаться,
        Conjugation::Плескаться,
        Conjugation::Жать,
        Conjugation::Въесться,
        Conjugation::Лезть,
        Conjugation::Вгрызться,
        Conjugation::Выровнять,
        Conjugation::Трепать,
        Conjugation::Трепетать,
        Conjugation::Разобрать,
        Conjugation::Пересидеть,
        Conjugation::Насесть,
        Conjugation::Устояться,
        Conjugation::Смеяться,
        Conjugation::Загнать,
        Conjugation::Помять,
        Conjugation::Гнить,
        Conjugation::Зачесть,
        Conjugation::Стелить,
        Conjugation::Перепеть,
        Conjugation::Везти,
        Conjugation::Сопрячь,
        Conjugation::Заволочься,
        Conjugation::Молоться,
        Conjugation::Сберечь,
        Conjugation::Стоять,
        Conjugation::Глохнуть,
        Conjugation::Просвистать,
        Conjugation::Обидеться,
        Conjugation::Молоть,
        Conjugation::Прискакать,
        Conjugation::Сплестись,
        Conjugation::Нагореть,
        Conjugation::Заспать,
        Conjugation::Тыкаться,
        Conjugation::Отослать,
        Conjugation::Дожить,
        Conjugation::Прожечь,
        Conjugation::Подняться,
        Conjugation::Брить,
        Conjugation::Уняться,
        Conjugation::Подобраться,
        Conjugation::Засечь,
        Conjugation::Постричь,
        Conjugation::Бриться,
        Conjugation::Сослаться,
        Conjugation::Мяться,
        Conjugation::Спеться,
        Conjugation::Свергнуться,
        Conjugation::Стелиться,
        Conjugation::Отгрестись,
        Conjugation::Видеть,
        Conjugation::Изобрести,
        Conjugation::Вырвать,
        Conjugation::Поехать,
        Conjugation::Стынуть,
        Conjugation::Ушибиться,
        Conjugation::Морщить,
        Conjugation::Жаться,
        Conjugation::Стереться,
        Conjugation::Столочь,
        Conjugation::Зассать,
        Conjugation::Зачесться,
        Conjugation::Нестись,
        Conjugation::Гнаться,
        Conjugation::Назваться,
        Conjugation::Избороздить,
        Conjugation::Пакоститься,
        Conjugation::Свянуть,
        Conjugation::Жеваться,
        Conjugation::Вырваться,
        Conjugation::Расплескать,
        Conjugation::Забыться,
        Conjugation::Застлать,
        Conjugation::Остеречься,
        Conjugation::Зажечься,
        Conjugation::Мести,
        Conjugation::Выспаться,
        Conjugation::Сыпаться,
        Conjugation::Услышать,
        Conjugation::Стереть,
        Conjugation::Разогнать,
        Conjugation::Размять,
        Conjugation::Столочься,
        Conjugation::Разреветься,
        Conjugation::Выпариться,
        Conjugation::Отсвистеться,
        Conjugation::Угрестись,
        Conjugation::Обойтись,
        Conjugation::Разогнаться,
        Conjugation::Выклевать,
        Conjugation::Стоить,
        Conjugation::Потчевать,
        Conjugation::Выпить,
        Conjugation::Нашептать,
        Conjugation::Закупорить,
        Conjugation::Смяться,
        Conjugation::Осмеять,
        Conjugation::Залгаться,
        Conjugation::Процвесть,
        Conjugation::Произвести,
        Conjugation::Поколебать,
        Conjugation::Измождать,
        Conjugation::Стонать,
        Conjugation::Достичь,
        Conjugation::Разжечь,
        Conjugation::Вынести,
        Conjugation::Прятаться,
        Conjugation::Сжаться,
        Conjugation::Реветь,
        Conjugation::Соваться,
        Conjugation::Выпасть,
        Conjugation::Исторгнуть,
        Conjugation::Налгать,
        Conjugation::Исхлестаться,
        Conjugation::Насытиться,
        Conjugation::Грясти,
        Conjugation::Обидеть,
        Conjugation::Замереть,
        Conjugation::Мочься,
        Conjugation::Проскочить,
        Conjugation::Захотеть,
        Conjugation::Хотеться,
        Conjugation::Висеть,
        Conjugation::Морщиться,
        Conjugation::Отжать,
        Conjugation::Измыслить,
        Conjugation::Выставиться,
        Conjugation::Выставить,
        Conjugation::Изъять,
        Conjugation::Выдвинуться,
        Conjugation::Хлестать,
        Conjugation::Плестись,
        Conjugation::Рассесться,
        Conjugation::Обжечься,
        Conjugation::Волгнуть,
        Conjugation::Стлаться,
        Conjugation::Распоясаться,
        Conjugation::Ссаться,
        Conjugation::Срастись,
        Conjugation::Выбрать,
        Conjugation::Выплести,
        Conjugation::Блюстись,
        Conjugation::Помочь,
        Conjugation::Пробежаться,
        Conjugation::Пролежать,
        Conjugation::Изныть,
        Conjugation::Служить,
        Conjugation::Принять,
        Conjugation::Высечь,
        Conjugation::Напрячь,
        Conjugation::Выдвинуть,
        Conjugation::Разъехаться,
        Conjugation::Вынестись,
        Conjugation::Истереть,
        Conjugation::Зачертить,
        Conjugation::Вывиться,
        Conjugation::Трепетаться,
        Conjugation::Растереться,
        Conjugation::Выползти,
        Conjugation::Доебсти,
        Conjugation::Изыти,
        Conjugation::Высвободить,
        Conjugation::Вырасти,
        Conjugation::Начаться,
        Conjugation::Выпереть,
        Conjugation::Опоясать,
        Conjugation::Вянуть,
        Conjugation::Заклясть,
        Conjugation::Клясться,
        Conjugation::Приняться,
        Conjugation::Вывести,
        Conjugation::Выбраться,
        Conjugation::Счесть,
        Conjugation::Внимать,
        Conjugation::Обмереть,
        Conjugation::Понудить,
        Conjugation::Одолеть,
        Conjugation::Отозвать,
        Conjugation::Помутить,
        Conjugation::Выгрести,
        Conjugation::Приобрестись,
        Conjugation::Уеть,
        Conjugation::Поулечься,
        Conjugation::Осечься,
        Conjugation::Наморщиться,
        Conjugation::Чтиться,
        Conjugation::Взбресть,
        Conjugation::Выпечься,
        Conjugation::Выместись,
        Conjugation::Убечь,
        Conjugation::Изъяться,
        Conjugation::Испиться,
        Conjugation::Позаводить,
        Conjugation::Закодить,
        Conjugation::Харассить,
        Conjugation::Рещи,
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

pub(super) static CONJUGATIONS: [Paradigm<'static>; 340] = [
    // Играть: 11,061 words (знать, играть, презирать, делать, уступать, скучать).
    conjugation!("играть", 11061, "~ть";
    stem non_past_1_sg: "~- like играть";
    stem past: "~- like играть";
    infinitive: "~ть";
    ),
    // Набираться: 7,870 words (отпочковываться, изъясняться, облокачиваться, кончаться, являться, сморкаться). Like Играть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("набираться", 7870, "~ть~я", like Играть with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~вши~ь";
    ),
    // Вибрировать: 3,654 words (мульчировать, координировать, использовать, чувствовать, почувствовать, целовать).
    conjugation!("вибрировать", 3654, "~овать";
    stem non_past_1_sg: "~у- like играть";
    stem past: "~ова- like играть";
    infinitive: "~овать";
    ),
    // Стыковаться: 2,100 words (тусоваться, использоваться, чувствоваться, почувствоваться, целоваться, абсорбироваться). Like Вибрировать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("стыковаться", 2100, "~овать~я", like Вибрировать with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~овавши~ь";
    ),
    // Ударить: 1,944 words (жалить, ужалить, помнить, беспокоить, увеличить, запомнить).
    conjugation!("ударить", 1944, "~ить";
    stem past: "~- like ударить";
    infinitive: "~ить";
    non_past_1: "~ю", "~им";
    non_past_2: "~ишь", "~ите";
    non_past_3: "~ит", "~ят";
    imperative: "~ь", "~ьте";
    participle: "~ящий", _, "~имый", _;
    gerund: "~я", _;
    ),
    // Палить: 1,249 words (говорить, поговорить, изменить, благодарить, винить, отменить). Like Ударить, except in 3 cells: imperative sg, imperative pl, participle past.pass.
    conjugation!("палить", 1249, "~ить", like Ударить;
    imperative: "~и", "~ите";
    participle: _, _, _, "~ённый";
    ),
    // Числиться: 1,106 words (изъясниться, соединиться, присоединиться, объясниться, валиться, приземлиться). Like Палить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("числиться", 1106, "~ить~я", like Палить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь";
    ),
    // Раздуть: 848 words (деревенеть, взять, одеревенеть, деревянеть, болеть, краснеть). Like Играть.
    conjugation!("раздуть", 848, "~ть", like Играть;
    stem past: "~- like раздуть";
    ),
    // Рвануть: 659 words (взбзднуть, хохотнуть, блевануть, пугнуть, гнуть, ткнуть).
    conjugation!("рвануть", 659, "~уть", [aspect: Perfective];
    stem past: "~у- like раздуть";
    infinitive: "~уть";
    non_past_1: "~у", "~ём";
    non_past_2: "~ёшь", "~ёте";
    non_past_3: "~ёт", "~ут";
    imperative: "~и", "~ите";
    participle: "~ущий", _, _, _;
    ),
    // Выделить: 625 words (учить, курить, покурить, кончить, закончить, варить). Like Палить.
    conjugation!("выделить", 625, "~ить", like Палить;
    stem past: "~- like ударить";
    ),
    // Усилиться: 534 words (ссориться, пялиться, ускориться, стариться, состариться, целиться). Like Ударить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("усилиться", 534, "~ить~я", like Ударить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь|~я~ь";
    ),
    // Тянуть: 480 words (выковырнуть, прыгнуть, пёрнуть, капнуть, шлёпнуть, крикнуть). Like Рвануть.
    conjugation!("тянуть", 480, "~уть", [aspect: Perfective], like Рвануть;
    stem non_past_1_sg: "~- like тянуть";
    ),
    // Обнажиться: 476 words (учиться, кончиться, страшиться, случиться, научиться, уменьшиться). Like Проскочить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("обнажиться", 476, "~ить~я", like Проскочить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь";
    ),
    // Любиться: 434 words (появиться, торопиться, стремиться, влюбиться, удивиться, остановиться). Like Восстановить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("любиться", 434, "~ить~я", like Восстановить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь";
    ),
    // Обернуться: 374 words (рехнуться, повернуться, проснуться, заткнуться, вернуться, улыбнуться). Like Рвануть with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 2 cells: participle past.pass, gerund past.
    conjugation!("обернуться", 374, "~уть~я", [aspect: Perfective], like Рвануть with "~я", "~ь" after "аеиоу";
    participle: _, _, _, derived;
    gerund: _, "~увши~ь";
    ),
    // Завибрировать: 344 words (завибрировать, фехтовать, завидовать, жестикулировать, аплодировать, пульсировать).
    conjugation!("завибрировать", 344, "~атьˇ";
    stem non_past_1_sg: "~у- like завибрировать";
    infinitive: "~атьˇ";
    past: "~алˇ", "~алаˇ", "~алоˇ", "~алиˇ";
    participle: _, "~авшийˇ", _, _;
    gerund: _, "~авˇ|~авшиˇ";
    ),
    // Обрушиться: 331 words (увеличиться, размножиться, кочевряжиться, дурачиться, спешиться, мучиться). Like Морщить with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 4 cells: imperative sg, participle pres.pass, participle past.pass, gerund past.
    conjugation!("обрушиться", 331, "~ить~я", like Морщить with "~я", "~ь" after "аеиоу";
    imperative: "~ь~я", _;
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь";
    ),
    // Восстановить: 319 words (уступить, любить, полюбить, возлюбить, вступить, купить). Like Палить, except in 2 cells: non_past_1 sg, participle past.pass.
    conjugation!("восстановить", 319, "~ить", like Палить;
    non_past_1: "~лю", _;
    participle: _, _, _, "~ленный";
    ),
    // Разводить: 294 words (происходить, приходить, ходить, находить, ездить, доходить).
    conjugation!("разводить", 294, "~дить";
    infinitive: "~дить";
    non_past_1: "~жу", "~дим";
    non_past_2: "~дишь", "~дите";
    non_past_3: "~дит", "~дят";
    past: "~дил", "~дила", "~дило", "~дили";
    imperative: "~ди", "~дите";
    participle: "~дящий", "~дивший", "~димый", "~женный";
    gerund: "~дя", "~див|~дивши";
    ),
    // Долбить: 294 words (дымить, удивить, бомбить, выступить, дрейфить, поступить). Like Восстановить, except in 1 cell: participle past.pass.
    conjugation!("долбить", 294, "~ить", like Восстановить;
    participle: _, _, _, "~лённый";
    ),
    // Расправиться: 289 words (нравиться, понравиться, готовиться, направиться, знакомиться, познакомиться). Like Трафить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("расправиться", 289, "~ить~я", like Трафить with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~ивши~ь";
    ),
    // Хватить: 279 words (светить, кутить, крутить, платить, шутить, пошутить).
    conjugation!("хватить", 279, "~тить";
    infinitive: "~тить";
    non_past_1: "~чу", "~тим";
    non_past_2: "~тишь", "~тите";
    non_past_3: "~тит", "~тят";
    past: "~тил", "~тила", "~тило", "~тили";
    imperative: "~ти", "~тите";
    participle: "~тящий", "~тивший", "~тимый", "~ченный";
    gerund: "~тя", "~тив|~тивши";
    ),
    // Представить: 276 words (забавить, восславить, готовить, грабить, заставить, править). Like Ударить, except in 2 cells: non_past_1 sg, participle past.pass.
    conjugation!("представить", 276, "~ить", like Ударить;
    non_past_1: "~лю", _;
    participle: _, _, _, "~ленный";
    ),
    // Расходиться: 270 words (находиться, трудиться, садиться, разводиться, родиться, потрудиться). Like Разводить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("расходиться", 270, "~дить~я", like Разводить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~дивши~ь";
    ),
    // Закатиться: 222 words (облокотиться, расплатиться, катиться, очутиться, портиться, суетиться). Like Хватить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("закатиться", 222, "~тить~я", like Хватить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~тивши~ь";
    ),
    // Тянуться: 219 words (грохнуться, чокнуться, оглянуться, тянуться, потянуться, откликнуться). Like Тянуть with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 2 cells: participle past.pass, gerund past.
    conjugation!("тянуться", 219, "~уть~я", [aspect: Perfective], like Тянуть with "~я", "~ь" after "аеиоу";
    participle: _, _, _, derived;
    gerund: _, "~увши~ь";
    ),
    // Залипнуть: 198 words (распухнуть, сдохнуть, замёрзнуть, высохнуть, погибнуть, окрепнуть).
    conjugation!("залипнуть", 198, "~нуть", [aspect: Perfective];
    stem non_past_1_sg: "~н- like тянуть";
    stem past: "~- like залипнуть";
    infinitive: "~нуть";
    ),
    // Сносить: 175 words (носить, спросить, приносить, переносить, косить, просить).
    conjugation!("сносить", 175, "~сить";
    infinitive: "~сить";
    non_past_1: "~шу", "~сим";
    non_past_2: "~сишь", "~сите";
    non_past_3: "~сит", "~сят";
    past: "~сил", "~сила", "~сило", "~сили";
    imperative: "~си", "~сите";
    participle: "~сящий", "~сивший", "~симый", "~шенный";
    gerund: "~ся", "~сив|~сивши";
    ),
    // Стучать: 167 words (держать, кричать, жужжать, мычать, принадлежать, лежать).
    conjugation!("стучать", 167, "~ать";
    stem non_past_1_sg: "~- like стучать";
    stem past: "~а- like играть";
    infinitive: "~ать";
    ),
    // Распуститься: 156 words (креститься, спуститься, сгуститься, опуститься, поместиться, переместиться).
    conjugation!("распуститься", 156, "~~титься";
    stem past: "~~ти- like распуститься";
    infinitive: "~~титься";
    non_past_1: "~щу~ь", "~~тимся";
    non_past_2: "~~тишься", "~~титесь";
    non_past_3: "~~тится", "~~тятся";
    imperative: "~~тись", "~~титесь";
    participle: "~~тящийся", _, _, _;
    gerund: "~~тясь", _;
    ),
    // Отметить: 142 words (ответить, встретить, заметить, утратить, тратить, отметить). Like Хватить, except in 2 cells: imperative sg, imperative pl.
    conjugation!("отметить", 142, "~тить", like Хватить;
    imperative: "~ть", "~тьте";
    ),
    // Защитить: 141 words (запретить, прекратить, крестить, посетить, защитить, сократить). Like Хватить, except in 2 cells: non_past_1 sg, participle past.pass.
    conjugation!("защитить", 141, "~тить", like Хватить;
    non_past_1: "~щу", _;
    participle: _, _, _, "~щённый";
    ),
    // Носиться: 130 words (соотноситься, согласиться, относиться, напроситься, произноситься, покоситься).
    conjugation!("носиться", 130, "~~иться";
    stem past: "~~и- like распуститься";
    infinitive: "~~иться";
    non_past_1: "~шу~ь", "~~имся";
    non_past_2: "~~ишься", "~~итесь";
    non_past_3: "~~ится", "~~ятся";
    imperative: "~~ись", "~~итесь";
    participle: "~~ящийся", _, _, _;
    gerund: "~~ясь", _;
    ),
    // Забросить: 119 words (красить, сбросить, украсить, повесить, весить, взвесить). Like Сносить, except in 2 cells: imperative sg, imperative pl.
    conjugation!("забросить", 119, "~сить", like Сносить;
    imperative: "~сь", "~сьте";
    ),
    // Засосать: 115 words (врать, ебать, ржать, заржать, соврать, рвать). Like Стучать, except in 1 cell: participle pres.pass.
    conjugation!("засосать", 115, "~ать", like Стучать;
    stem non_past_1_sg: "~- like засосать";
    participle: _, _, derived, _;
    ),
    // Топтать: 115 words (хохотать, захохотать, прятать, спрятать, щекотать, лепетать).
    conjugation!("топтать", 115, "~тать";
    stem non_past_1_sg: "~ч- like топтать";
    stem past: "~та- like играть";
    infinitive: "~тать";
    ),
    // Встретиться: 113 words (охотиться, заботиться, встретиться, пятиться, отметиться, позаботиться). Like Отметить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("встретиться", 113, "~тить~я", like Отметить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~тивши~ь";
    ),
    // Перестроиться: 106 words (беспокоиться, успокоиться, приклеиться, строиться, устроиться, настроиться). Like Стоить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("перестроиться", 106, "~ить~я", like Стоить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь";
    ),
    // Развеять: 105 words (баять, лаять, чуять, сеять, хаять, охаять). Like Играть, except in 1 cell: infinitive.
    conjugation!("развеять", 105, "~ять", like Играть;
    stem past: "~я- like играть";
    infinitive: "~ять";
    ),
    // Показать: 105 words (сказать, промазать, показать, связать, резать, лизать).
    conjugation!("показать", 105, "~зать";
    stem non_past_1_sg: "~ж- like топтать";
    stem past: "~за- like играть";
    infinitive: "~зать";
    ),
    // Прошипеть: 102 words (сгореть, загреметь, гореть, храпеть, кипеть, терпеть). Like Восстановить, except in 2 cells: infinitive, participle past.pass.
    conjugation!("прошипеть", 102, "~еть", like Восстановить;
    stem past: "~е- like прошипеть";
    infinitive: "~еть";
    participle: _, _, _, derived;
    ),
    // Трафить: 101 words (суесловить, буравить, брасопить, дыбить, шароёбить, стрёмить). Like Представить, except in 2 cells: participle pres.pass, gerund past.
    conjugation!("трафить", 101, "~ить", [aspect: Imperfective], like Представить;
    participle: _, _, derived, _;
    gerund: _, "~ивши|~ив";
    ),
    // Держаться: 97 words (воздержаться, держаться, послышаться, содержаться, задержаться, помчаться). Like Стучать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("держаться", 97, "~ать~я", like Стучать with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~авши~ь";
    ),
    // Сорваться: 96 words (ебаться, стебаться, усраться, обосраться, дождаться, заебаться). Like Засосать with `~я` after each pattern (`~ь` after а, е, и, у, я), except in 4 cells: past n, past pl, participle past.pass, gerund past.
    conjugation!("сорваться", 96, "~ать~я", like Засосать with "~я", "~ь" after "аеиуя";
    past: _, _, "~ало~ь|~ало~ь", "~али~ь|~али~ь";
    participle: _, _, _, derived;
    gerund: _, "~авши~ь";
    ),
    // Наладиться: 95 words (ладиться, наладиться, сгрудиться, заладиться, повадиться, приладиться). Like Наладить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("наладиться", 95, "~дить~я", like Наладить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~дивши~ь";
    ),
    // Вывозить: 90 words (возить, привозить, скользить, грозить, выразить, грузить).
    conjugation!("вывозить", 90, "~зить";
    infinitive: "~зить";
    non_past_1: "~жу", "~зим";
    non_past_2: "~зишь", "~зите";
    non_past_3: "~зит", "~зят";
    past: "~зил", "~зила", "~зило", "~зили";
    imperative: "~зи", "~зите";
    participle: "~зящий", "~зивший", "~зимый", "~женный";
    gerund: "~зя", "~зив|~зивши";
    ),
    // Переброситься: 89 words (выситься, возвыситься, повыситься, свеситься, наброситься, повеситься). Like Носиться, except in 2 cells: imperative sg, imperative pl.
    conjugation!("переброситься", 89, "~~иться", like Носиться;
    imperative: "~~ься", "~~ьтесь";
    ),
    // Перевернуть: 88 words (перевернуть, повернуть, шепнуть, вернуть, взметнуть, свернуть).
    conjugation!("перевернуть", 88, "~е~уть", [aspect: Perfective];
    stem non_past_1_sg: "~е~- like перевернуть";
    infinitive: "~е~уть";
    past: "~е~ул", "~е~ула", "~е~уло", "~е~ули";
    participle: _, "~е~увший", _, "~ё~утый";
    gerund: _, "~е~ув|~е~увши";
    ),
    // Елозить: 87 words (лазить, заморозить, морозить, конфузить, унизить, снизить). Like Вывозить, except in 2 cells: imperative sg, imperative pl.
    conjugation!("елозить", 87, "~зить", like Вывозить;
    imperative: "~зь", "~зьте";
    ),
    // Подкинуть: 86 words (покинуть, тронуть, кинуть, клюнуть, плюнуть, сунуть). Like Тянуть, except in 1 cell: participle pres.act.
    conjugation!("подкинуть", 86, "~уть", [aspect: Perfective], like Тянуть;
    stem non_past_1_sg: "~- like подкинуть";
    participle: derived, _, _, _;
    ),
    // Зарядить: 86 words (щадить, пощадить, опередить, зарядить, отрядить, следить). Like Разводить, except in 1 cell: participle past.pass.
    conjugation!("зарядить", 86, "~дить", like Разводить;
    participle: _, _, _, "~жённый";
    ),
    // Наладить: 81 words (гладить, погладить, лихорадить, бредить, ладить, наладить). Like Разводить, except in 2 cells: imperative sg, imperative pl.
    conjugation!("наладить", 81, "~дить", like Разводить;
    imperative: "~дь", "~дьте";
    ),
    // Отдавать: 77 words (давать, воссоздавать, создавать, издавать, уставать, предавать).
    conjugation!("отдавать", 77, "~вать";
    stem past: "~ва- like прошипеть";
    infinitive: "~вать";
    non_past_1: "~ю", "~ём";
    non_past_2: "~ёшь", "~ёте";
    non_past_3: "~ёт", "~ют";
    imperative: "~вай", "~вайте";
    participle: "~ющий", _, "~ваемый", _;
    gerund: "~вая", _;
    ),
    // Выразиться: 76 words (сразиться, возиться, выразиться, выгрузиться, отразиться, грузиться). Like Вывозить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("выразиться", 76, "~зить~я", like Вывозить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~зивши~ь";
    ),
    // Коптить: 75 words (коптить, приютить, закоптить, кипятить, вскипятить, закипятить). Like Хватить, except in 1 cell: participle past.pass.
    conjugation!("коптить", 75, "~тить", like Хватить;
    participle: _, _, _, "~чённый";
    ),
    // Развеяться: 72 words (надеяться, каяться, покаяться, маяться, измаяться, отчаяться). Like Развеять with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("развеяться", 72, "~ять~я", like Развеять with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~явши~ь";
    ),
    // Забить: 70 words (пить, бить, лить, вить, шить, побить).
    conjugation!("забить", 70, "~ить";
    stem past: "~и- like раздуть";
    infinitive: "~ить";
    non_past_1: "~ью", "~ьём";
    non_past_2: "~ьёшь", "~ьёте";
    non_past_3: "~ьёт", "~ьют";
    imperative: "~ей", "~ейте";
    participle: "~ьющий", _, _, _;
    gerund: "~ья", _;
    ),
    // Станцевать: 67 words (танцевать, потанцевать, облицевать, вальцевать, потчевать, станцевать). Like Вибрировать, except in 7 cells: infinitive, past m, past f, past n, past pl, participle past.act, ….
    conjugation!("станцевать", 67, "~евать", like Вибрировать;
    infinitive: "~евать";
    past: "~евал", "~евала", "~евало", "~евали";
    participle: _, "~евавший", _, _;
    gerund: _, "~евав|~евавши";
    ),
    // Стать: 65 words (стать, устать, застрять, перестать, надеть, достать). Like Залипнуть, except in 2 cells: infinitive, participle pres.act.
    conjugation!("стать", 65, "~ть", [aspect: Perfective], like Залипнуть;
    stem non_past_1_sg: "~н- like подкинуть";
    stem past: "~- like раздуть";
    infinitive: "~ть";
    participle: derived, _, _, _;
    ),
    // Стушеваться: 65 words (стушеваться, тушеваться, зарубцеваться, вытанцеваться, набушеваться, натанцеваться). Like Станцевать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("стушеваться", 65, "~евать~я", like Станцевать with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~евавши~ь";
    ),
    // Сблизиться: 64 words (приблизиться, сконфузиться, близиться, снизиться, сузиться, сблизиться). Like Елозить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("сблизиться", 64, "~зить~я", like Елозить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~зивши~ь";
    ),
    // Зевать: 63 words (зевать, оседлать, хлебать, седлать, верстать, сверстать).
    conjugation!("зевать", 63, "~е~ть";
    stem non_past_1_sg: "~е~- like играть";
    infinitive: "~е~ть";
    past: "~е~л", "~е~ла", "~е~ло", "~е~ли";
    participle: _, "~е~вший", _, "~ё~нный";
    gerund: _, "~е~в|~е~вши";
    ),
    // Насытить: 62 words (допустить, пропустить, чистить, похитить, пустить, упустить). Like Отметить, except in 2 cells: non_past_1 sg, participle past.pass.
    conjugation!("насытить", 62, "~тить", like Отметить;
    non_past_1: "~щу", _;
    participle: _, _, _, "~щенный";
    ),
    // Отвоевать: 60 words (мухлевать, горевать, малевать, полевать, чаевать, соболевать).
    conjugation!("отвоевать", 60, "~евать";
    stem non_past_1_sg: "~ю- like играть";
    stem past: "~- like отвоевать";
    infinitive: "~евать";
    ),
    // Возбудить: 60 words (освободить, победить, предупредить, повредить, руководить, обсудить). Like Разводить, except in 1 cell: participle past.pass.
    conjugation!("возбудить", 60, "~дить", like Разводить;
    participle: _, _, _, "~ждённый";
    ),
    // Бухтеть: 59 words (лететь, полететь, взлететь, вертеть, вылететь, прилететь). Like Хватить, except in 7 cells: infinitive, past m, past f, past n, past pl, participle past.act, ….
    conjugation!("бухтеть", 59, "~теть", like Хватить;
    infinitive: "~теть";
    past: "~тел", "~тела", "~тело", "~тели";
    participle: _, "~тевший", _, _;
    gerund: _, "~тев|~тевши";
    ),
    // Обтечь: 57 words (печь, испечь, спечь, стечь, течь, развлечь).
    conjugation!("обтечь", 57, "~ечь";
    stem non_past_1_sg: "~е- like обтечь";
    infinitive: "~ечь";
    past: "~ёк", "~екла", "~екло", "~екли";
    participle: _, "~ёкший", _, "~ечённый";
    gerund: _, "~ёкши";
    ),
    // Дудеть: 55 words (бздеть, набздеть, пердеть, выглядеть, глядеть, поглядеть). Like Зарядить, except in 7 cells: infinitive, past m, past f, past n, past pl, participle past.act, ….
    conjugation!("дудеть", 55, "~деть", like Зарядить;
    infinitive: "~деть";
    past: "~дел", "~дела", "~дело", "~дели";
    participle: _, "~девший", _, _;
    gerund: _, "~дев|~девши";
    ),
    // Виться: 54 words (литься, биться, добиться, напиться, налиться, пробиться).
    conjugation!("виться", 54, "~ить~я";
    infinitive: "~ить~я";
    non_past_1: "~ью~ь", "~ьём~я";
    non_past_2: "~ьёшь~я", "~ьёте~ь";
    non_past_3: "~ьёт~я", "~ьют~я";
    past: "~ил~я|~ил~я", "~ила~ь", "~ило~ь|~ило~ь", "~или~ь|~или~ь";
    imperative: "~ей~я", "~ейте~ь";
    participle: "~ьющий~я", "~ивший~я", _, _;
    gerund: "~ья~ь", "~ивши~ь";
    ),
    // Сунуться: 54 words (двинуться, прикинуться, кинуться, дотронуться, тронуться, ринуться). Like Подкинуть with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 2 cells: participle past.pass, gerund past.
    conjugation!("сунуться", 54, "~уть~я", [aspect: Perfective], like Подкинуть with "~я", "~ь" after "аеиоу";
    participle: _, _, _, derived;
    gerund: _, "~увши~ь";
    ),
    // Раскрыться: 54 words (мыться, помыться, скрыться, открыться, умыться, срыться). Like Открыть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("раскрыться", 54, "~ыть~я", like Открыть with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~ывши~ь";
    ),
    // Заглохнуть: 52 words (достигнуть, проникнуть, возникнуть, затихнуть, подвергнуть, расторгнуть). Like Залипнуть, except in 1 cell: participle pres.act.
    conjugation!("заглохнуть", 52, "~нуть", [aspect: Perfective], like Залипнуть;
    stem past: "~- like заглохнуть";
    participle: derived, _, _, _;
    ),
    // Отказаться: 52 words (казаться, оказаться, показаться, отказаться, обязаться, высказаться). Like Показать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("отказаться", 52, "~зать~я", like Показать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~завши~ь";
    ),
    // Колоть: 52 words (полоть, колоть, пороть, выполоть, прополоть, выпороть).
    conjugation!("колоть", 52, "~оть";
    stem non_past_1_sg: "~- like колоть";
    stem past: "~о- like раздуть";
    infinitive: "~оть";
    ),
    // Чесаться: 52 words (подписаться, записаться, писаться, расписаться, вписаться, описаться).
    conjugation!("чесаться", 52, "~~аться";
    stem past: "~~а- like распуститься";
    infinitive: "~~аться";
    non_past_1: "~шу~ь", "~шем~я";
    non_past_2: "~шешь~я", "~шете~ь";
    non_past_3: "~шет~я", "~шут~я";
    imperative: "~ши~ь", "~шите~ь";
    participle: "~шущий~я", _, _, _;
    gerund: "~ша~ь", _;
    ),
    // Влечься: 49 words (отречься, увлечься, растечься, отвлечься, стечься, влечься). Like Обтечь with `~ь` after each pattern (`~я` after й, к, м, т, ь), except in 2 cells: participle pres.pass, participle past.pass.
    conjugation!("влечься", 49, "~ечь~я", like Обтечь with "~ь", "~я" after "йкмть";
    participle: _, _, derived, derived;
    ),
    // Ползти: 49 words (идти, пасти, спасти, ползти, припасти, упасти). Like Засосать, except in 8 cells: infinitive, past m, past f, past n, past pl, participle past.act, ….
    conjugation!("ползти", 49, "~ти", like Засосать;
    stem non_past_1_sg: "~- like идти";
    infinitive: "~ти";
    past: "~", "~ла", "~ло", "~ли";
    participle: _, "~ший", _, "~ённый";
    gerund: _, "~ши";
    ),
    // Сычевать: 48 words (бичевать, воевать, завоевать, корчевать, отвоевать, повоевать). Like Станцевать.
    conjugation!("сычевать", 48, "~евать", like Станцевать;
    stem past: "~- like отвоевать";
    ),
    // Отдаваться: 48 words (издаваться, оставаться, сдаваться, удаваться, раздаваться, признаваться). Like Отдавать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle pres.pass, gerund past.
    conjugation!("отдаваться", 48, "~вать~я", [aspect: Imperfective], like Отдавать with "~ь", "~я" after "йлмть";
    participle: _, _, derived, _;
    gerund: _, "~вавши~ь";
    ),
    // Пасть: 47 words (класть, пропасть, напасть, красть, украсть, пасть).
    conjugation!("пасть", 47, "~сть";
    stem non_past_1_sg: "~д- like идти";
    infinitive: "~сть";
    past: "~л", "~ла", "~ло", "~ли";
    participle: _, "~вший", _, "~денный";
    gerund: _, "~в|~вши";
    ),
    // Убрать: 47 words (брать, звать, позвать, избрать, назвать, собрать). Like Засосать with `ˇ` after each pattern.
    conjugation!("убрать", 47, "~атьˇ", like Засосать with "ˇ";
    ),
    // Разбить: 44 words (сшить, разбить, сбить, свить, развить, разлить).
    conjugation!("разбить", 44, "~~ить", [aspect: Perfective];
    stem past: "~~и- like раздуть";
    infinitive: "~~ить";
    non_past_1: "~о~ью", "~о~ьём";
    non_past_2: "~о~ьёшь", "~о~ьёте";
    non_past_3: "~о~ьёт", "~о~ьют";
    imperative: "~~ей", "~~ейте";
    ),
    // Отобразить: 43 words (вообразить, отразить, исказить, разить, сразить, водрузить). Like Вывозить, except in 1 cell: participle past.pass.
    conjugation!("отобразить", 43, "~зить", like Вывозить;
    participle: _, _, _, "~жённый";
    ),
    // Глядеться: 42 words (вглядеться, наглядеться, оглядеться, засидеться, приглядеться, отсидеться). Like Дудеть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("глядеться", 42, "~деть~я", like Дудеть with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~девши~ь";
    ),
    // Снести: 42 words (изнести, принести, привезти, произнести, донести, перенести). Like Перевернуть, except in 8 cells: infinitive, past m, past f, past n, past pl, participle past.act, ….
    conjugation!("снести", 42, "~е~ти", [aspect: Perfective], like Перевернуть;
    infinitive: "~е~ти";
    past: "~ё~", "~е~ла", "~е~ло", "~е~ли";
    participle: _, "~ё~ший", _, "~е~ённый";
    gerund: _, "~е~я|~ё~ши";
    ),
    // Клевать: 42 words (плевать, клевать, жевать, пожевать, наплевать, прожевать). Like Отвоевать, except in 1 cell: participle pres.pass.
    conjugation!("клевать", 42, "~евать", like Отвоевать;
    stem non_past_1_sg: "~ю- like клевать";
    participle: _, _, derived, _;
    ),
    // Сдать: 41 words (дать, воссоздать, создать, издать, предать, выдать).
    conjugation!("сдать", 41, "~ть", [aspect: Perfective];
    infinitive: "~ть";
    non_past_1: "~м", "~дим";
    non_past_2: "~шь", "~дите";
    non_past_3: "~ст", "~дут";
    past: "~л|~л", "~ла", "~ло", "~ли|~ли";
    imperative: "~й", "~йте";
    participle: _, "~вший", _, "~нный";
    gerund: _, "~в|~вши";
    ),
    // Колоться: 41 words (бороться, приколоться, расколоться, колоться, напороться, побороться). Like Колоть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("колоться", 41, "~оть~я", like Колоть with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~овши~ь";
    ),
    // Отъехать: 41 words (махать, брехать, объехать, подъехать, пахать, помахать).
    conjugation!("отъехать", 41, "~хать";
    stem non_past_1_sg: "~ш- like топтать";
    stem past: "~ха- like играть";
    infinitive: "~хать";
    ),
    // Топтаться: 39 words (метаться, топтаться, расхохотаться, заметаться, шептаться, потоптаться). Like Топтать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("топтаться", 39, "~тать~я", like Топтать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~тавши~ь";
    ),
    // Открыть: 39 words (изныть, мыть, рыть, вырыть, подрыть, выть).
    conjugation!("открыть", 39, "~ыть";
    stem non_past_1_sg: "~о- like играть";
    stem past: "~ы- like раздуть";
    infinitive: "~ыть";
    ),
    // Сбиться: 38 words (влиться, сбиться, развиться, взвиться, разбиться, отбиться). Like Разбить with `~я` after each pattern (`~ь` after а, е, и, о, ю), except in 2 cells: participle past.pass, gerund past.
    conjugation!("сбиться", 38, "~~ить~я", [aspect: Perfective], like Разбить with "~я", "~ь" after "аеиою";
    participle: _, _, _, derived;
    gerund: _, "~~ивши~ь";
    ),
    // Выписать: 37 words (писать, написать, подписать, приписать, описать, записать). Like Отъехать, except in 1 cell: infinitive.
    conjugation!("выписать", 37, "~сать", like Отъехать;
    stem past: "~са- like играть";
    infinitive: "~сать";
    ),
    // Искусить: 37 words (пригласить, оросить, огласить, бесить, провозгласить, моросить). Like Сносить, except in 1 cell: participle past.pass.
    conjugation!("искусить", 37, "~сить", like Сносить;
    participle: _, _, _, "~шённый";
    ),
    // Помыть: 36 words (открыть, помыть, закрыть, раскрыть, нарыть, покрыть). Like Раздуть with `ˇ` after each pattern.
    conjugation!("помыть", 36, "~тьˇ", [aspect: Perfective], like Раздуть with "ˇ";
    ),
    // Развести: 36 words (провести, перевести, увести, завести, повести, довести).
    conjugation!("развести", 36, "~ести", [aspect: Perfective];
    stem non_past_1_sg: "~ед- like перевернуть";
    infinitive: "~ести";
    past: "~ёл", "~ела", "~ело", "~ели";
    participle: _, "~едший", _, "~едённый";
    gerund: _, "~едя|~едши";
    ),
    // Обратиться: 35 words (превратиться, обратиться, прекратиться, возвратиться, смутиться, возмутиться). Like Защитить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("обратиться", 35, "~тить~я", [aspect: Perfective], like Защитить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~тивши~ь|~тя~ь";
    ),
    // Отпустить: 35 words (вырастить, костить, вымостить, честить, обесчестить, бесчестить).
    conjugation!("отпустить", 35, "~стить";
    infinitive: "~стить";
    non_past_1: "~щу", "~стим";
    non_past_2: "~стишь", "~стите";
    non_past_3: "~стит", "~стят";
    past: "~стил", "~стила", "~стило", "~стили";
    imperative: "~сти", "~стите";
    participle: "~стящий", "~стивший", "~стимый", "~щенный";
    gerund: "~стя", "~стив|~стивши";
    ),
    // Расчесать: 34 words (чесать, тесать, расчесать, почесать, причесать, обтесать).
    conjugation!("расчесать", 34, "~есать";
    stem non_past_1_sg: "~еш- like топтать";
    infinitive: "~есать";
    past: "~есал", "~есала", "~есало", "~есали";
    participle: _, "~есавший", _, "~ёсанный";
    gerund: _, "~есав|~есавши";
    ),
    // Возместить: 33 words (нарастить, поместить, переместить, возместить, известить, оповестить). Like Отпустить, except in 1 cell: participle past.pass.
    conjugation!("возместить", 33, "~стить", [aspect: Perfective], like Отпустить;
    participle: _, _, _, "~щённый";
    ),
    // Загореться: 33 words (рассмотреться, смотреться, загореться, предусмотреться, просмотреться, присмотреться). Like Гореть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle pres.pass, gerund past.
    conjugation!("загореться", 33, "~еть~я", like Гореть with "~ь", "~я" after "йлмть";
    participle: _, _, derived, _;
    gerund: _, "~евши~ь";
    ),
    // Щипать: 31 words (засыпать, дремать, задремать, сыпать, насыпать, высыпать).
    conjugation!("щипать", 31, "~ать";
    stem past: "~а- like играть";
    infinitive: "~ать";
    non_past_1: "~лю", "~лем";
    non_past_2: "~лешь", "~лете";
    non_past_3: "~лет", "~лют";
    imperative: "~ли", "~лите";
    participle: "~лющий", _, "~аемый", _;
    gerund: "~ля", _;
    ),
    // Сплести: 31 words (сплести, подмести, взгнести, помести, смести, оплести).
    conjugation!("сплести", 31, "~ести", [aspect: Perfective];
    stem non_past_1_sg: "~ет- like перевернуть";
    infinitive: "~ести";
    past: "~ёл", "~ела", "~ело", "~ели";
    participle: _, "~ётший", _, "~етённый";
    gerund: _, "~етя|~ётши";
    ),
    // Отвоеваться: 31 words (отвоеваться, навоеваться, довоеваться, развоеваться, изгореваться, нагореваться). Like Отвоевать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("отвоеваться", 31, "~евать~я", like Отвоевать with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~евавши~ь";
    ),
    // Трепаться: 30 words (колебаться, поколебаться, трепаться, истрепаться, заколебаться, затрепаться). Like Щипать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("трепаться", 30, "~ать~я", like Щипать with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~авши~ь";
    ),
    // Обыскать: 30 words (искать, полоскать, отыскать, поискать, разыскать, обыскать).
    conjugation!("обыскать", 30, "~скать";
    stem non_past_1_sg: "~- like обыскать";
    stem past: "~ска- like играть";
    infinitive: "~скать";
    ),
    // Сковать: 29 words (ковать, подковать, совать, основать, сновать, приковать). Like Вибрировать, except in 1 cell: participle pres.pass.
    conjugation!("сковать", 29, "~овать", like Вибрировать;
    stem non_past_1_sg: "~у- like клевать";
    participle: _, _, derived, _;
    ),
    // Резаться: 29 words (врезаться, резаться, мазаться, зарезаться, нарезаться, размазаться). Like Показать with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 4 cells: imperative sg, imperative pl, participle past.pass, gerund past.
    conjugation!("резаться", 29, "~зать~я", like Показать with "~я", "~ь" after "аеиоу";
    imperative: "~жь~я", "~жьте~ь";
    participle: _, _, _, derived;
    gerund: _, "~завши~ь";
    ),
    // Трястись: 29 words (трястись, пастись, сотрястись, спастись, затрястись, стрястись). Like Ползти with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 2 cells: participle pres.pass, participle past.pass.
    conjugation!("трястись", 29, "~ти~ь", like Ползти with "~ь", "~я" after "~ймть";
    participle: _, _, derived, derived;
    ),
    // Просвистеть: 29 words (блестеть, свистеть, хрустеть, шелестеть, заблестеть, насвистеть). Like Отпустить, except in 2 cells: infinitive, participle past.pass.
    conjugation!("просвистеть", 29, "~стеть", like Отпустить;
    stem past: "~сте- like прошипеть";
    infinitive: "~стеть";
    participle: _, _, _, derived;
    ),
    // Завестись: 27 words (развестись, произвестись, свестись, довестись, привестись, ввестись).
    conjugation!("завестись", 27, "~е~тись", [aspect: Perfective];
    infinitive: "~е~тись";
    non_past_1: "~еду~ь", "~едём~я";
    non_past_2: "~едёшь~я", "~едёте~ь";
    non_past_3: "~едёт~я", "~едут~я";
    past: "~ёл~я", "~ела~ь", "~ело~ь", "~ели~ь";
    imperative: "~еди~ь", "~едите~ь";
    participle: _, "~едший~я", _, _;
    gerund: _, "~едя~ь|~едши~ь";
    ),
    // Обволочь: 27 words (мочь, смочь, помочь, сволочь, волочь, приволочь).
    conjugation!("обволочь", 27, "~чь";
    infinitive: "~чь";
    non_past_1: "~ку", "~чём";
    non_past_2: "~чёшь", "~чёте";
    non_past_3: "~чёт", "~кут";
    past: "~к", "~кла", "~кло", "~кли";
    imperative: "~ки", "~ките";
    participle: "~кущий", "~кший", _, "~чённый";
    gerund: _, "~кши";
    ),
    // Насочинять: 27 words (причинять, сочинять, вытеснять, учинять, стеснять, оттеснять).
    conjugation!("насочинять", 27, "~ять";
    stem non_past_1_sg: "~я- like играть";
    infinitive: "~ять";
    past: "~ял", "~яла", "~яло", "~яли";
    participle: _, "~явший", _, "~ённый";
    gerund: _, "~яв|~явши";
    ),
    // Набраться: 26 words (драться, собраться, придраться, добраться, браться, убраться).
    conjugation!("набраться", 26, "~~ать~я";
    infinitive: "~~ать~я";
    non_past_1: "~е~у~ь", "~е~ём~я";
    non_past_2: "~е~ёшь~я", "~е~ёте~ь";
    non_past_3: "~е~ёт~я", "~е~ут~я";
    past: "~~ал~я|~~ал~я", "~~ала~ь", "~~ало~ь|~~ало~ь", "~~али~ь|~~али~ь";
    imperative: "~е~и~ь", "~е~ите~ь";
    participle: "~е~ущий~я", "~~авший~я", _, _;
    gerund: "~е~я~ь", "~~авши~ь";
    ),
    // Плеваться: 26 words (плеваться, расплеваться, наклеваться, наплеваться, облеваться, обплеваться). Like Клевать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("плеваться", 26, "~евать~я", like Клевать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~евавши~ь";
    ),
    // Стричься: 26 words (напрячься, достичься, стричься, остричься, обстричься, подстричься). Like Постричь with `~ь` after each pattern (`~я` after г, й, м, т, ь), except in 1 cell: participle past.pass.
    conjugation!("стричься", 26, "~чь~я", [aspect: Perfective], like Постричь with "~ь", "~я" after "гймть";
    participle: _, _, _, derived;
    ),
    // Распасться: 26 words (красться, попасться, распасться, подкрасться, вкрасться, спасться).
    conjugation!("распасться", 26, "~~ться";
    infinitive: "~~ться";
    non_past_1: "~ду~ь", "~дём~я";
    non_past_2: "~дёшь~я", "~дёте~ь";
    non_past_3: "~дёт~я", "~дут~я";
    past: "~л~я", "~ла~ь", "~ло~ь", "~ли~ь";
    imperative: "~ди~ь", "~дите~ь";
    participle: "~дущий~я", "~вший~я", _, _;
    gerund: "~дя~ь", "~вши~ь";
    ),
    // Плакать: 25 words (плакать, тыкать, оплакать, заплакать, поплакать, мурлыкать).
    conjugation!("плакать", 25, "~кать";
    stem non_past_1_sg: "~ч- like плакать";
    stem past: "~ка- like играть";
    infinitive: "~кать";
    ),
    // Зайти: 25 words (произойти, найти, пойти, дойти, выйти, прийти).
    conjugation!("зайти", 25, "~йти", [aspect: Perfective];
    stem non_past_1_sg: "~йд- like перевернуть";
    infinitive: "~йти";
    past: "~шёл", "~шла", "~шло", "~шли";
    participle: _, "~шедший", _, "~йдённый";
    gerund: _, "~йдя|~шедши";
    ),
    // Меркнуть: 24 words (исчезнуть, привыкнуть, крепнуть, гибнуть, дрыхнуть, гаснуть). Like Залипнуть, except in 3 cells: past m, participle past.act, gerund past.
    conjugation!("меркнуть", 24, "~нуть", like Залипнуть;
    past: "~|~нул", _, _, _;
    participle: _, "~нувший", _, _;
    gerund: _, "~нув|~нувши";
    ),
    // Разлететься: 24 words (вертеться, разлететься, завертеться, отвертеться, довертеться, навертеться). Like Бухтеть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("разлететься", 24, "~теть~я", like Бухтеть with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~тевши~ь";
    ),
    // Упереться: 24 words (запереться, упереться, опереться, простереться, тереться, потереться). Like Затереть with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 3 cells: participle pres.act, participle past.pass, gerund past.
    conjugation!("упереться", 24, "~е~еть~я", [aspect: Perfective], like Затереть with "~ь", "~я" after "~ймть";
    participle: "~~ущий~я", _, _, derived;
    gerund: _, "~ё~ши~ь";
    ),
    // Заесть: 23 words (есть, съесть, поесть, надоесть, выесть, разъесть). Like Пасть, except in 9 cells: non_past_1 sg, non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, non_past_3 pl, ….
    conjugation!("заесть", 23, "~сть", [aspect: Perfective], like Пасть;
    non_past_1: "~м", "~дим";
    non_past_2: "~шь", "~дите";
    non_past_3: "~ст", "~дят";
    imperative: "~шь", "~шьте";
    participle: "~дящий", _, _, _;
    ),
    // Грести: 23 words (грести, погрести, сгрести, разгрести, загрести, наскрести).
    conjugation!("грести", 23, "~ести", [aspect: Perfective];
    stem non_past_1_sg: "~еб- like засосать";
    infinitive: "~ести";
    past: "~ёб", "~ебла", "~ебло", "~ебли";
    participle: _, "~ёбший", _, "~ебённый";
    gerund: _, "~ёбши";
    ),
    // Терпеться: 23 words (терпеться, натерпеться, обтерпеться, притерпеться, раскипеться, расшуметься). Like Прошипеть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle pres.pass, gerund past.
    conjugation!("терпеться", 23, "~еть~я", like Прошипеть with "~ь", "~я" after "йлмть";
    participle: _, _, derived, _;
    gerund: _, "~евши~ь";
    ),
    // Почать: 23 words (побежать, начать, избежать, выбежать, убежать, сбежать).
    conjugation!("почать", 23, "~ать", [aspect: Perfective];
    stem non_past_1_sg: "~н- like перевернуть";
    stem past: "~а- like раздуть";
    infinitive: "~ать";
    ),
    // Затереть: 23 words (тереть, мереть, упереть, распростереть, потереть, протереть).
    conjugation!("затереть", 23, "~е~еть";
    stem non_past_1_sg: "~~- like перевернуть";
    infinitive: "~е~еть";
    past: "~ё~", "~ё~ла", "~ё~ло", "~ё~ли";
    participle: _, "~ё~ший", _, "~ё~тый";
    gerund: _, "~е~ев|~ё~ши";
    ),
    // Ужиться: 22 words (житься, прижиться, ужиться, разжиться, сжиться, вжиться). Like Дожить with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 3 cells: past pl, participle past.pass, gerund past.
    conjugation!("ужиться", 22, "~ть~я", like Дожить with "~я", "~ь" after "аеиоу";
    past: _, _, _, "~ли~ь";
    participle: _, _, _, derived;
    gerund: _, "~вши~ь";
    ),
    // Вторгнуться: 22 words (вторгнуться, подвергнуться, проникнуться, слипнуться, выдохнуться, смеркнуться). Like Залипнуть with `~ь` after each pattern (`~я` after ~, й, м, т, ь).
    conjugation!("вторгнуться", 22, "~нуть~я", [aspect: Perfective], like Залипнуть with "~ь", "~я" after "~ймть";
    ),
    // Наплыть: 21 words (жить, плыть, отплыть, выплыть, слыть, прослыть).
    conjugation!("наплыть", 21, "~ть";
    stem non_past_1_sg: "~в- like засосать";
    stem past: "~- like прошипеть";
    infinitive: "~ть";
    ),
    // Просмотреть: 21 words (презреть, посмотреть, рассмотреть, предусмотреть, осмотреть, подсмотреть). Like Прошипеть, except in 3 cells: participle pres.act, participle pres.pass, gerund pres.
    conjugation!("просмотреть", 21, "~еть", [aspect: Perfective], like Прошипеть;
    stem non_past_1_sg: "~- like просмотреть";
    stem past: "~е- like играть";
    participle: derived, _, derived, _;
    gerund: derived, _;
    ),
    // Гореть: 20 words (смотреть, велеть, кишеть, звенеть, обозреть, призреть). Like Прошипеть, except in 1 cell: non_past_1 sg.
    conjugation!("гореть", 20, "~еть", like Прошипеть;
    non_past_1: "~ю", _;
    ),
    // Отдаться: 20 words (издаться, удаться, сдаться, раздаться, выдаться, даться). Like Сдать with `~я` after each pattern (`~ь` after а, е, и), except in 4 cells: non_past_3 sg, past n, participle past.pass, gerund past.
    conjugation!("отдаться", 20, "~ть~я", [aspect: Perfective], like Сдать with "~я", "~ь" after "аеи";
    non_past_3: "~~тся", _;
    past: _, _, "~ло~ь|~ло~ь", _;
    participle: _, _, _, derived;
    gerund: _, "~вши~ь";
    ),
    // Расстаться: 20 words (остаться, расстаться, одеться, раздеться, переодеться, достаться). Like Стать with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 2 cells: participle past.pass, gerund past.
    conjugation!("расстаться", 20, "~ть~я", [aspect: Perfective], like Стать with "~я", "~ь" after "аеиоу";
    participle: _, _, _, derived;
    gerund: _, "~вши~ь";
    ),
    // Унестись: 20 words (произнестись, донестись, отнестись, пронестись, понестись, перенестись). Like Снести with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 1 cell: participle past.pass.
    conjugation!("унестись", 20, "~е~ти~ь", [aspect: Perfective], like Снести with "~ь", "~я" after "~ймть";
    participle: _, _, _, derived;
    ),
    // Грызть: 20 words (грызть, обгрызть, огрызть, догрызть, загрызть, изгрызть). Like Ползти, except in 1 cell: infinitive.
    conjugation!("грызть", 20, "~ть", like Ползти;
    stem past: "~- like грызть";
    infinitive: "~ть";
    ),
    // Взъебать: 20 words (заебать, проебать, поебать, разъебать, наебать, объебать).
    conjugation!("взъебать", 20, "~е~ать", [aspect: Perfective];
    stem non_past_1_sg: "~е~- like засосать";
    infinitive: "~е~ать";
    past: "~е~ал", "~е~ала", "~е~ало", "~е~али";
    participle: _, "~е~авший", _, "~ё~анный";
    gerund: _, "~е~ав|~е~авши";
    ),
    // Дорасти: 19 words (расти, возрасти, порасти, зарасти, нарасти, подрасти).
    conjugation!("дорасти", 19, "~а~ти";
    stem non_past_1_sg: "~а~т- like засосать";
    stem past: "~о~- like залипнуть";
    infinitive: "~а~ти";
    ),
    // Отнять: 19 words (поднять, снять, обнять, отнять, приподнять, разнять).
    conjugation!("отнять", 19, "~ять", [aspect: Perfective];
    stem non_past_1_sg: "~им- like заглохнуть";
    stem past: "~я- like раздуть";
    infinitive: "~ять";
    ),
    // Забыть: 19 words (быть, забыть, побыть, сбыть, пребыть, убыть).
    conjugation!("забыть", 19, "~ыть";
    stem non_past_1_sg: "~уд- like подкинуть";
    stem past: "~ы- like раздуть";
    infinitive: "~ыть";
    ),
    // Лечь: 19 words (лечь, прилечь, залечь, облечь, пролечь, налечь).
    conjugation!("лечь", 19, "~ечь", [aspect: Perfective];
    infinitive: "~ечь";
    non_past_1: "~ягу", "~яжем";
    non_past_2: "~яжешь", "~яжете";
    non_past_3: "~яжет", "~ягут";
    past: "~ёг", "~егла", "~егло", "~егли";
    imperative: "~яг", "~ягте";
    participle: _, "~ёгший", _, _;
    gerund: _, "~ёгши";
    ),
    // Зашибить: 19 words (вышибить, зашибить, ушибить, сшибить, прошибить, пришибить). Like Ползти, except in 7 cells: infinitive, participle pres.act, participle past.act, participle pres.pass, participle past.pass, gerund pres, ….
    conjugation!("зашибить", 19, "~ить", [aspect: Perfective], like Ползти;
    infinitive: "~ить";
    participle: derived, "~ивший", derived, "~ленный";
    gerund: derived, "~ив|~ивши";
    ),
    // Понять: 19 words (понять, занять, нанять, унять, донять, перенять).
    conjugation!("понять", 19, "~ятьˇ";
    stem non_past_1_sg: "~йм- like понять";
    stem past: "~я- like помыть";
    infinitive: "~ятьˇ";
    ),
    // Домахаться: 19 words (колыхаться, набрехаться, напахаться, отбрехаться, размахаться, выпахаться). Like Отъехать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("домахаться", 19, "~хать~я", like Отъехать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~хавши~ь";
    ),
    // Плескаться: 18 words (плескаться, отыскаться, выплескаться, доискаться, обыскаться, полоскаться).
    conjugation!("плескаться", 18, "~~каться";
    stem past: "~~ка- like распуститься";
    infinitive: "~~каться";
    non_past_1: "~щу~ь", "~щем~я";
    non_past_2: "~щешь~я", "~щете~ь";
    non_past_3: "~щет~я", "~щут~я";
    imperative: "~щи~ь", "~щите~ь";
    participle: "~щущий~я", _, _, _;
    gerund: "~ща~ь", _;
    ),
    // Жать: 17 words (нажать, выжать, жать, пожать, зажать, прижать).
    conjugation!("жать", 17, "~ать";
    stem non_past_1_sg: "~м- like засосать";
    stem past: "~а- like раздуть";
    infinitive: "~ать";
    ),
    // Въесться: 17 words (наесться, въесться, объесться, приесться, взъесться, заесться). Like Отдаться, except in 7 cells: infinitive, non_past_3 pl, past m, past n, past pl, imperative sg, ….
    conjugation!("въесться", 17, "~~ться", like Отдаться;
    infinitive: "~~ться";
    non_past_3: _, "~дят~я";
    past: "~л~я", _, "~ло~ь", "~ли~ь";
    imperative: "~шь~я", "~шьте~ь";
    ),
    // Лезть: 17 words (залезть, лезть, полезть, слезть, пролезть, облезть). Like Грызть, except in 8 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, imperative sg, imperative pl, ….
    conjugation!("лезть", 17, "~ть", like Грызть;
    non_past_1: _, "~ем";
    non_past_2: "~ешь", "~ете";
    non_past_3: "~ет", _;
    imperative: "~ь", "~ьте";
    participle: _, _, derived, derived;
    ),
    // Вгрызться: 17 words (вгрызться, нагрызться, отгрызться, погрызться, разлезться, прогрызться). Like Грызть with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 2 cells: participle pres.pass, participle past.pass.
    conjugation!("вгрызться", 17, "~ть~я", like Грызть with "~ь", "~я" after "~ймть";
    participle: _, _, derived, derived;
    ),
    // Выровнять: 17 words (выровнять, приравнять, прировнять, сравнять, сровнять, уравнять). Like Насочинять, except in 4 cells: participle pres.act, participle pres.pass, participle past.pass, gerund pres.
    conjugation!("выровнять", 17, "~ять", [aspect: Perfective], like Насочинять;
    participle: derived, _, derived, "~енный";
    gerund: derived, _;
    ),
    // Трепать: 17 words (трепать, потрепать, растрепать, истрепать, встрепать, затрепать).
    conjugation!("трепать", 17, "~е~ать";
    stem non_past_1_sg: "~е~л- like колоть";
    infinitive: "~е~ать";
    past: "~е~ал", "~е~ала", "~е~ало", "~е~али";
    participle: _, "~е~авший", _, "~ё~анный";
    gerund: _, "~е~ав|~е~авши";
    ),
    // Трепетать: 16 words (клеветать, трепетать, роптать, скрежетать, затрепетать, оклеветать). Like Обыскать, except in 3 cells: infinitive, participle pres.pass, participle past.pass.
    conjugation!("трепетать", 16, "~тать", like Обыскать;
    stem past: "~та- like прошипеть";
    infinitive: "~тать";
    participle: _, _, derived, derived;
    ),
    // Разобрать: 16 words (вобрать, разобрать, подобрать, отобрать, ободрать, содрать).
    conjugation!("разобрать", 16, "~о~~ать", [aspect: Perfective];
    stem non_past_1_sg: "~~е~- like перевернуть";
    stem past: "~о~~а- like играть";
    infinitive: "~о~~ать";
    ),
    // Пересидеть: 16 words (посидеть, просидеть, отсидеть, усидеть, насидеть, пересидеть). Like Дудеть, except in 4 cells: participle pres.act, participle pres.pass, participle past.pass, gerund pres.
    conjugation!("пересидеть", 16, "~деть", [aspect: Perfective], like Дудеть;
    participle: derived, _, derived, "~женный";
    gerund: derived, _;
    ),
    // Насесть: 15 words (сесть, засесть, присесть, осесть, подсесть, пересесть).
    conjugation!("насесть", 15, "~есть", [aspect: Perfective];
    stem non_past_1_sg: "~яд- like подкинуть";
    stem past: "~е- like прошипеть";
    infinitive: "~есть";
    ),
    // Устояться: 15 words (бояться, состояться, забояться, побояться, устояться, достояться). Like Стоять with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("устояться", 15, "~ять~я", like Стоять with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~явши~ь";
    ),
    // Смеяться: 15 words (смеяться, засмеяться, рассмеяться, посмеяться, досмеяться, надсмеяться). Like Осмеять with `~я` after each pattern (`~ь` after а, е, и, о, ю), except in 4 cells: participle pres.act, participle past.pass, gerund pres, gerund past.
    conjugation!("смеяться", 15, "~ять~я", like Осмеять with "~я", "~ь" after "аеиою";
    participle: "~ющий~я", _, _, derived;
    gerund: "~я~ь", "~явши~ь";
    ),
    // Загнать: 15 words (гнать, догнать, выгнать, погнать, пригнать, изгнать).
    conjugation!("загнать", 15, "~~ать";
    stem non_past_1_sg: "~о~- like просмотреть";
    stem past: "~~а- like играть";
    infinitive: "~~ать";
    ),
    // Помять: 15 words (мять, помять, распять, замять, домять, вымять).
    conjugation!("помять", 15, "~ять";
    stem non_past_1_sg: "~н- like засосать";
    stem past: "~я- like раздуть";
    infinitive: "~ять";
    ),
    // Гнить: 15 words (гнить, сгнить, прогнить, загнить, догнить, изгнить). Like Играть, except in 8 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, participle pres.act, participle pres.pass, ….
    conjugation!("гнить", 15, "~ть", like Играть;
    non_past_1: _, "~ём";
    non_past_2: "~ёшь", "~ёте";
    non_past_3: "~ёт", _;
    participle: derived, _, derived, derived;
    gerund: derived, _;
    ),
    // Зачесть: 15 words (прочесть, честь, предпочесть, вычесть, учесть, почесть).
    conjugation!("зачесть", 15, "~есть";
    stem non_past_1_sg: "~т- like перевернуть";
    infinitive: "~есть";
    past: "~ёл", "~ла", "~ло", "~ли";
    participle: _, _, _, "~тённый";
    gerund: _, "~тя|~ётши";
    ),
    // Стелить: 15 words (стелить, постелить, застелить, расстелить, устелить, зиждить). Like Выделить, except in 6 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, non_past_3 pl, participle pres.act.
    conjugation!("стелить", 15, "~ить", like Выделить;
    non_past_1: _, "~ем";
    non_past_2: "~ешь", "~ете";
    non_past_3: "~ет", "~ют";
    participle: "~ющий", _, _, _;
    ),
    // Перепеть: 14 words (петь, допеть, запеть, напеть, пропеть, воспеть).
    conjugation!("перепеть", 14, "~еть";
    stem non_past_1_sg: "~о- like клевать";
    stem past: "~е- like раздуть";
    infinitive: "~еть";
    ),
    // Везти: 14 words (нести, везти, заебти, поебти, взъебти, уебти). Like Снести, except in 1 cell: gerund past.
    conjugation!("везти", 14, "~е~ти", like Снести;
    stem non_past_1_sg: "~е~- like идти";
    gerund: _, "~ё~ши";
    ),
    // Сопрячь: 14 words (пренебречь, спрячь, сопрячь, перенапрячь, отпрячь, перепрячь).
    conjugation!("сопрячь", 14, "~чь", [aspect: Perfective];
    stem non_past_1_sg: "~- like сопрячь";
    infinitive: "~чь";
    past: "~г", "~гла", "~гло", "~гли";
    participle: _, "~гший", _, "~жённый";
    gerund: _, "~гши";
    ),
    // Заволочься: 14 words (заволочься, обволочься, взволочься, вволочься, доволочься, переволочься). Like Обволочь with `~ь` after each pattern (`~я` after й, к, м, т, ь), except in 2 cells: participle pres.act, participle past.pass.
    conjugation!("заволочься", 14, "~чь~я", [aspect: Perfective], like Обволочь with "~ь", "~я" after "йкмть";
    participle: derived, _, _, derived;
    ),
    // Молоться: 14 words (вымолоться, молоться, замолоться, измолоться, намолоться, обмолоться). Like Молоть with `~ь` after each pattern (`~я` after й, м, т, ь), except in 3 cells: past m, participle past.pass, gerund past.
    conjugation!("молоться", 14, "~о~оть~я", like Молоть with "~ь", "~я" after "ймть";
    past: "~оло~~я", _, _, _;
    participle: _, _, _, derived;
    gerund: _, "~о~овши~ь";
    ),
    // Сберечь: 14 words (стеречь, предостеречь, приберечь, сберечь, уберечь, подстеречь).
    conjugation!("сберечь", 14, "~ечь";
    stem non_past_1_sg: "~е- like сберечь";
    infinitive: "~ечь";
    past: "~ёг", "~егла", "~егло", "~егли";
    participle: _, "~ёгший", _, "~ежённый";
    gerund: _, "~ёгши";
    ),
    // Стоять: 14 words (стоять, настоять, постоять, состоять, отстоять, выстоять). Like Развеять, except in 7 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, non_past_3 pl, participle pres.act, ….
    conjugation!("стоять", 14, "~ять", like Развеять;
    non_past_1: _, "~им";
    non_past_2: "~ишь", "~ите";
    non_past_3: "~ит", "~ят";
    participle: "~ящий", _, derived, _;
    ),
    // Глохнуть: 14 words (пухнуть, сохнуть, пахнуть, глохнуть, дрогнуть, липнуть). Like Меркнуть, except in 2 cells: participle past.act, gerund past.
    conjugation!("глохнуть", 14, "~нуть", like Меркнуть;
    participle: _, "~ший|~нувший", _, _;
    gerund: _, "~нув|~ши|~нувши";
    ),
    // Просвистать: 14 words (свистать, насвистать, посвистать, дристать, просвистать, высвистать). Like Трепетать, except in 1 cell: infinitive.
    conjugation!("просвистать", 14, "~стать", like Трепетать;
    stem past: "~ста- like играть";
    infinitive: "~стать";
    ),
    // Обидеться: 14 words (обидеться, видеться, привидеться, предвидеться, навидеться, свидеться). Like Видеть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("обидеться", 14, "~деть~я", like Видеть with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~девши~ь";
    ),
    // Молоть: 13 words (молоть, смолоть, домолоть, замолоть, намолоть, обмолоть).
    conjugation!("молоть", 13, "~о~оть";
    stem non_past_1_sg: "~е~- like колоть";
    stem past: "~о~о- like раздуть";
    infinitive: "~о~оть";
    ),
    // Прискакать: 13 words (скакать, отскакать, заскакать, поскакать, наскакать, прискакать). Like Плакать, except in 1 cell: participle past.pass.
    conjugation!("прискакать", 13, "~кать", like Плакать;
    stem non_past_1_sg: "~ч- like топтать";
    participle: _, _, _, derived;
    ),
    // Сплестись: 13 words (поплестись, переплестись, заплестись, сплестись, проплестись, доплестись).
    conjugation!("сплестись", 13, "~е~тись", [aspect: Perfective];
    infinitive: "~е~тись";
    non_past_1: "~ету~ь", "~етём~я";
    non_past_2: "~етёшь~я", "~етёте~ь";
    non_past_3: "~етёт~я", "~етут~я";
    past: "~ёл~я", "~ела~ь", "~ело~ь", "~ели~ь";
    imperative: "~ети~ь", "~етите~ь";
    participle: _, "~ётший~я", _, _;
    gerund: _, "~етя~ь";
    ),
    // Нагореть: 13 words (нагореть, отгореть, отзвенеть, подзагореть, позвенеть, пообгореть). Like Просмотреть, except in 1 cell: gerund past.
    conjugation!("нагореть", 13, "~еть", like Просмотреть;
    gerund: _, "~евши|~ев";
    ),
    // Заспать: 13 words (спать, поспать, проспать, переспать, заспать, отоспать). Like Стучать, except in 5 cells: non_past_1 sg, non_past_3 pl, participle pres.act, participle pres.pass, gerund pres.
    conjugation!("заспать", 13, "~ать", like Стучать;
    non_past_1: "~лю", _;
    non_past_3: _, "~ят";
    participle: derived, _, derived, _;
    gerund: derived, _;
    ),
    // Тыкаться: 13 words (расплакаться, тыкаться, плакаться, доскакаться, исплакаться, наплакаться). Like Плакать with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 2 cells: participle past.pass, gerund past.
    conjugation!("тыкаться", 13, "~кать~я", like Плакать with "~я", "~ь" after "аеиоу";
    participle: _, _, _, derived;
    gerund: _, "~кавши~ь";
    ),
    // Отослать: 13 words (послать, выслать, прислать, услать, подослать, сослать).
    conjugation!("отослать", 13, "~с~ать", [aspect: Perfective];
    stem non_past_1_sg: "~ш~- like отослать";
    stem past: "~с~а- like играть";
    infinitive: "~с~ать";
    ),
    // Дожить: 13 words (ожить, зажить, пожить, выжить, пережить, дожить). Like Наплыть, except in 6 cells: past m, past n, past pl, participle pres.act, participle past.pass, gerund pres.
    conjugation!("дожить", 13, "~ть", [aspect: Perfective], like Наплыть;
    past: "~л|~л", _, "~ло|~ло", "~ли|~ли";
    participle: derived, _, _, "~тый|~тый";
    gerund: derived, _;
    ),
    // Прожечь: 12 words (жечь, зажечь, пожечь, прижечь, прожечь, возжечь). Like Сопрячь, except in 5 cells: infinitive, past m, participle pres.act, participle past.act, gerund past.
    conjugation!("прожечь", 12, "~ечь", like Сопрячь;
    infinitive: "~ечь";
    past: "~ёг", _, _, _;
    participle: "~гущий", "~ёгший", _, _;
    gerund: _, "~ёгши";
    ),
    // Подняться: 12 words (подняться, обняться, сняться, приподняться, отняться, засняться).
    conjugation!("подняться", 12, "~ять~я", [aspect: Perfective];
    infinitive: "~ять~я";
    non_past_1: "~иму~ь", "~имем~я";
    non_past_2: "~имешь~я", "~имете~ь";
    non_past_3: "~имет~я", "~имут~я";
    past: "~ял~я|~ял~я", "~яла~ь", "~яло~ь|~яло~ь", "~яли~ь|~яли~ь";
    imperative: "~ими~ь", "~имите~ь";
    participle: _, "~явший~я", _, _;
    gerund: _, "~явши~ь";
    ),
    // Брить: 12 words (брить, побрить, выбрить, обрить, добрить, забрить). Like Забить.
    conjugation!("брить", 12, "~ить", like Забить;
    stem non_past_1_sg: "~е- like играть";
    ),
    // Уняться: 12 words (заняться, наняться, поняться, уняться, доняться, переняться).
    conjugation!("уняться", 12, "~нять~я", [aspect: Perfective];
    infinitive: "~нять~я";
    non_past_1: "~йму~ь", "~ймём~я";
    non_past_2: "~ймёшь~я", "~ймёте~ь";
    non_past_3: "~ймёт~я", "~ймут~я";
    past: "~нял~я|~нял~я", "~няла~ь", "~няло~ь", "~няли~ь";
    imperative: "~йми~ь", "~ймите~ь";
    participle: _, "~нявший~я", _, _;
    gerund: _, "~нявши~ь";
    ),
    // Подобраться: 12 words (разобраться, взобраться, подобраться, разодраться, взодраться, вобраться). Like Разобрать with `~я` after each pattern (`~ь` after а, е, и, у), except in 4 cells: past n, past pl, participle past.pass, gerund past.
    conjugation!("подобраться", 12, "~о~~ать~я", [aspect: Perfective], like Разобрать with "~я", "~ь" after "аеиу";
    past: _, _, "~о~~ало~ь|~о~~ало~ь", "~о~~али~ь|~о~~али~ь";
    participle: _, _, _, derived;
    gerund: _, "~о~~авши~ь";
    ),
    // Засечь: 12 words (усечь, сечь, изречь, пересечь, пресечь, засечь). Like Обтечь, except in 4 cells: past m, participle past.act, participle pres.pass, gerund past.
    conjugation!("засечь", 12, "~ечь", like Обтечь;
    past: "~ёк|~ек", _, _, _;
    participle: _, "~екший|~ёкший", derived, _;
    gerund: _, "~екши|~ёкши";
    ),
    // Постричь: 12 words (стричь, подстричь, остричь, постричь, обстричь, достричь). Like Сопрячь, except in 2 cells: participle pres.act, participle past.pass.
    conjugation!("постричь", 12, "~чь", like Сопрячь;
    participle: "~гущий", _, _, "~женный";
    ),
    // Бриться: 12 words (бриться, побриться, перебриться, выбриться, обриться, пробриться). Like Брить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("бриться", 12, "~ить~я", like Брить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь";
    ),
    // Сослаться: 12 words (сослаться, выслаться, дослаться, заслаться, ниспослаться, отослаться). Like Отослать with `~ь` after each pattern (`~я` after й, м, т, ь), except in 3 cells: past m, participle past.pass, gerund past.
    conjugation!("сослаться", 12, "~с~ать~я", [aspect: Perfective], like Отослать with "~ь", "~я" after "ймть";
    past: "~сла~~я", _, _, _;
    participle: _, _, _, derived;
    gerund: _, "~с~авши~ь";
    ),
    // Мяться: 12 words (замяться, мяться, помяться, примяться, вымяться, домяться). Like Помять with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 4 cells: participle pres.act, participle past.pass, gerund pres, gerund past.
    conjugation!("мяться", 12, "~ять~я", like Помять with "~ь", "~я" after "йлмть";
    participle: derived, _, _, derived;
    gerund: derived, "~явши~ь";
    ),
    // Спеться: 12 words (петься, спеться, допеться, распеться, напеться, воспеться). Like Перепеть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("спеться", 12, "~еть~я", like Перепеть with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~евши~ь";
    ),
    // Свергнуться: 12 words (свергнуться, разверзнуться, низвергнуться, подвигнуться, сверзнуться, исторгнуться). Like Залипнуть with `~ь` after each pattern (`~я` after м, т, ь), except in 3 cells: past m, participle pres.act, participle past.act.
    conjugation!("свергнуться", 12, "~нуть~я", [aspect: Perfective], like Залипнуть with "~ь", "~я" after "мть";
    past: derived, _, _, _;
    participle: derived, "~нувший~я|~ший~я", _, _;
    ),
    // Стелиться: 12 words (зиждиться, расстелиться, стелиться, созиждиться, взъемлиться, постелиться). Like Стелить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("стелиться", 12, "~ить~я", like Стелить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь";
    ),
    // Отгрестись: 12 words (сгрестись, выгрестись, выскрестись, прискрестись, заскрестись, отгрестись).
    conjugation!("отгрестись", 12, "~е~тись", [aspect: Perfective];
    infinitive: "~е~тись";
    non_past_1: "~ебу~ь", "~ебём~я";
    non_past_2: "~ебёшь~я", "~ебёте~ь";
    non_past_3: "~ебёт~я", "~ебут~я";
    past: "~ёб~я", "~ебла~ь", "~ебло~ь", "~ебли~ь";
    imperative: "~еби~ь", "~ебите~ь";
    participle: _, "~ёбший~я", _, _;
    gerund: _, "~ебя~ь";
    ),
    // Видеть: 12 words (видеть, ненавидеть, предвидеть, возненавидеть, завидеть, провидеть). Like Дудеть, except in 2 cells: imperative sg, imperative pl.
    conjugation!("видеть", 12, "~деть", like Дудеть;
    stem past: "~де- like играть";
    imperative: "~дь", "~дьте";
    ),
    // Изобрести: 12 words (изобрести, приобрести, обрести, домести, доцвести, промести). Like Сплести, except in 2 cells: participle past.act, gerund past.
    conjugation!("изобрести", 12, "~ести", [aspect: Perfective], like Сплести;
    participle: _, "~етший", _, _;
    gerund: _, "~етя|~етши";
    ),
    // Вырвать: 12 words (выебать, вырвать, выждать, высосать, заклать, глаголать). Like Засосать, except in 2 cells: participle pres.act, gerund pres.
    conjugation!("вырвать", 12, "~ать", like Засосать;
    stem non_past_1_sg: "~- like заглохнуть";
    participle: derived, _, _, _;
    gerund: derived, _;
    ),
    // Поехать: 11 words (поехать, ехать, приехать, уехать, выехать, переехать).
    conjugation!("поехать", 11, "~хать";
    stem past: "~ха- like прошипеть";
    infinitive: "~хать";
    non_past_1: "~ду", "~дем";
    non_past_2: "~дешь", "~дете";
    non_past_3: "~дет", "~дут";
    imperative: "~зжай", "~зжайте";
    ),
    // Стынуть: 11 words (стынуть, застынуть, остынуть, простынуть, постынуть, настынуть). Like Стать, except in 3 cells: infinitive, participle pres.act, participle past.pass.
    conjugation!("стынуть", 11, "~нуть", like Стать;
    infinitive: "~нуть";
    participle: "~нущий", _, _, derived;
    ),
    // Ушибиться: 11 words (ошибиться, ушибиться, зашибиться, прошибиться, вышибиться, пришибиться). Like Зашибить with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("ушибиться", 11, "~ить~я", [aspect: Perfective], like Зашибить with "~ь", "~я" after "~ймть";
    participle: _, _, _, derived;
    gerund: _, "~ивши~ь";
    ),
    // Морщить: 11 words (упорядочить, морщить, выпучить, сморщить, таращить, вытаращить). Like Ударить, except in 5 cells: non_past_1 sg, non_past_3 pl, imperative sg, participle pres.act, gerund pres.
    conjugation!("морщить", 11, "~ить", like Ударить;
    non_past_1: "~у", _;
    non_past_3: _, "~ат";
    imperative: "~и|~ь", _;
    participle: "~ащий", _, _, _;
    gerund: "~а", _;
    ),
    // Жаться: 11 words (прижаться, жаться, пожаться, прожаться, ужаться, выжаться). Like Жать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("жаться", 11, "~ать~я", like Жать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~авши~ь";
    ),
    // Стереться: 11 words (стереться, отпереться, подтереться, втереться, впереться, обтереться). Like Стереть with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("стереться", 11, "~~е~еть~я", [aspect: Perfective], like Стереть with "~ь", "~я" after "~ймть";
    participle: _, _, _, derived;
    gerund: _, "~~ё~ши~ь";
    ),
    // Столочь: 11 words (столочь, потолочь, истолочь, втолочь, затолочь, натолочь). Like Обволочь, except in 5 cells: infinitive, past m, participle pres.act, participle past.act, gerund past.
    conjugation!("столочь", 11, "~очь", [aspect: Perfective], like Обволочь;
    infinitive: "~очь";
    past: "~ок", _, _, _;
    participle: derived, "~окший", _, _;
    gerund: _, "~окши";
    ),
    // Зассать: 11 words (ссать, сцать, обоссать, зассать, поссать, проссать). Like Вырвать, except in 6 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, imperative sg, imperative pl.
    conjugation!("зассать", 11, "~ать", like Вырвать;
    non_past_1: _, "~ым";
    non_past_2: "~ышь", "~ыте";
    non_past_3: "~ыт", _;
    imperative: "~ы", "~ыте";
    ),
    // Зачесться: 11 words (учесться, расчесться, зачесться, почесться, обчесться, причесться).
    conjugation!("зачесться", 11, "~е~ться";
    infinitive: "~е~ться";
    non_past_1: "~ту~ь", "~тём~я";
    non_past_2: "~тёшь~я", "~тёте~ь";
    non_past_3: "~тёт~я", "~тут~я";
    past: "~ёл~я", "~ла~ь", "~ло~ь", "~ли~ь";
    imperative: "~ти~ь", "~тите~ь";
    gerund: _, "~тя~ь";
    ),
    // Нестись: 10 words (нестись, везтись, повезтись, свезтись, перевезтись, наебтись). Like Везти with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 2 cells: participle pres.pass, participle past.pass.
    conjugation!("нестись", 10, "~е~ти~ь", like Везти with "~ь", "~я" after "~ймть";
    participle: _, _, derived, derived;
    ),
    // Гнаться: 10 words (гнаться, погнаться, угнаться, загнаться, догнаться, пригнаться).
    conjugation!("гнаться", 10, "~~ать~я";
    infinitive: "~~ать~я";
    non_past_1: "~о~ю~ь", "~о~им~я";
    non_past_2: "~о~ишь~я", "~о~ите~ь";
    non_past_3: "~о~ит~я", "~о~ят~я";
    past: "~~ал~я", "~~ала~ь", "~~ало~ь|~~ало~ь", "~~али~ь|~~али~ь";
    imperative: "~о~и~ь", "~о~ите~ь";
    participle: "~о~ящий~я", "~~авший~я", _, _;
    gerund: "~о~я~ь", "~~авши~ь";
    ),
    // Назваться: 10 words (вызваться, назваться, зваться, дозваться, призваться, самоназваться). Like Гнаться, except in 8 cells: non_past_1 sg, non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, non_past_3 pl, ….
    conjugation!("назваться", 10, "~~ать~я", like Гнаться;
    non_past_1: "~о~у~ь", "~о~ём~я";
    non_past_2: "~о~ёшь~я", "~о~ёте~ь";
    non_past_3: "~о~ёт~я", "~о~ут~я";
    past: "~~ал~я|~~ал~я", _, _, _;
    participle: "~о~ущий~я", _, _, _;
    ),
    // Избороздить: 10 words (нагромоздить, взгромоздить, избороздить, взбороздить, загромоздить, пригвоздить).
    conjugation!("избороздить", 10, "~здить", [aspect: Perfective];
    stem non_past_1_sg: "~з- like пересидеть";
    infinitive: "~здить";
    past: "~здил", "~здила", "~здило", "~здили";
    participle: _, "~здивший", _, "~ждённый";
    gerund: _, "~здив|~здивши";
    ),
    // Пакоститься: 10 words (заневеститься, засовеститься, невеститься, испакоститься, чихвоститься, пакоститься). Like Распуститься, except in 2 cells: imperative sg, imperative pl.
    conjugation!("пакоститься", 10, "~~титься", like Распуститься;
    imperative: "~~ться", "~~тьтесь";
    ),
    // Свянуть: 10 words (обвянуть, повянуть, привянуть, призавянуть, отвянуть, подвянуть). Like Стынуть, except in 3 cells: participle pres.act, participle past.act, gerund past.
    conjugation!("свянуть", 10, "~нуть", [aspect: Perfective], like Стынуть;
    participle: derived, "~нувший", _, _;
    gerund: _, "~нувши";
    ),
    // Жеваться: 10 words (нажеваться, жеваться, дожеваться, зажеваться, пережеваться, прожеваться). Like Стушеваться, except in 4 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg.
    conjugation!("жеваться", 10, "~евать~я", like Стушеваться;
    non_past_1: _, "~уём~я";
    non_past_2: "~уёшь~я", "~уёте~ь";
    non_past_3: "~уёт~я", _;
    ),
    // Вырваться: 10 words (вырваться, выебаться, высраться, выткаться, закармливаться, высосаться). Like Стонать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 1 cell: gerund past.
    conjugation!("вырваться", 10, "~ать~я", like Стонать with "~ь", "~я" after "йлмть";
    gerund: _, "~авши~ь";
    ),
    // Расплескать: 10 words (плескать, рукоплескать, расплескать, зарукоплескать, наплескать, оплескать).
    conjugation!("расплескать", 10, "~ескать";
    stem non_past_1_sg: "~е- like обыскать";
    infinitive: "~ескать";
    past: "~ескал", "~ескала", "~ескало", "~ескали";
    participle: _, "~ескавший", _, "~ёсканный";
    gerund: _, "~ескав|~ескавши";
    ),
    // Забыться: 9 words (забыться, сбыться, избыться, перезабыться, подзабыться, позабыться). Like Забыть with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 2 cells: participle past.pass, gerund past.
    conjugation!("забыться", 9, "~ыть~я", [aspect: Perfective], like Забыть with "~я", "~ь" after "аеиоу";
    participle: _, _, _, derived;
    gerund: _, "~ывши~ь";
    ),
    // Застлать: 9 words (стлать, постлать, застлать, устлать, выстлать, достлать). Like Загнать.
    conjugation!("застлать", 9, "~~ать", like Загнать;
    stem non_past_1_sg: "~е~- like застлать";
    ),
    // Остеречься: 9 words (остеречься, поостеречься, постеречься, стеречься, уберечься, сберечься). Like Сберечь with `~ь` after each pattern (`~я` after г, й, м, т, ь), except in 2 cells: participle pres.pass, participle past.pass.
    conjugation!("остеречься", 9, "~ечь~я", like Сберечь with "~ь", "~я" after "гймть";
    participle: _, _, derived, derived;
    ),
    // Зажечься: 9 words (зажечься, ожечься, нажечься, жечься, возжечься, пережечься). Like Прожечь with `~ь` after each pattern (`~я` after г, й, м, т, ь), except in 1 cell: participle past.pass.
    conjugation!("зажечься", 9, "~ечь~я", like Прожечь with "~ь", "~я" after "гймть";
    participle: _, _, _, derived;
    ),
    // Мести: 9 words (гнести, плести, мести, цвести, расцвести, рассвести). Like Сплести, except in 1 cell: gerund past.
    conjugation!("мести", 9, "~ести", like Сплести;
    stem non_past_1_sg: "~ет- like засосать";
    gerund: _, "~ётши";
    ),
    // Выспаться: 9 words (выспаться, спаться, отоспаться, доспаться, заспаться, наспаться). Like Заспать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("выспаться", 9, "~ать~я", like Заспать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~авши~ь";
    ),
    // Сыпаться: 9 words (рассыпаться, посыпаться, сыпаться, осыпаться, высыпаться, отсыпаться). Like Трепаться, except in 6 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, imperative sg, imperative pl.
    conjugation!("сыпаться", 9, "~ать~я", like Трепаться;
    non_past_1: _, "~лем~я|~ем~я";
    non_past_2: "~лешь~я|~ешь~я", "~лете~ь|~ете~ь";
    non_past_3: "~лет~я|~ет~я", _;
    imperative: "~ь~я", "~ьте~ь";
    ),
    // Услышать: 9 words (услышать, расслышать, заслышать, прослышать, недослышать, послышать). Like Заспать, except in 4 cells: non_past_1 sg, non_past_3 pl, imperative sg, imperative pl.
    conjugation!("услышать", 9, "~ать", [aspect: Perfective], like Заспать;
    non_past_1: "~у", _;
    non_past_3: _, "~ат";
    imperative: "~ь", "~ьте";
    ),
    // Стереть: 8 words (стереть, подпереть, спереть, обтереть, втереть, впереть).
    conjugation!("стереть", 8, "~~е~еть", [aspect: Perfective];
    stem non_past_1_sg: "~о~~- like перевернуть";
    infinitive: "~~е~еть";
    past: "~~ё~", "~~ё~ла", "~~ё~ло", "~~ё~ли";
    participle: _, "~~ё~ший", _, "~~ё~тый";
    gerund: _, "~~е~ев|~~ё~ши";
    ),
    // Разогнать: 8 words (подогнать, обогнать, отогнать, разогнать, согнать, вогнать). Like Разобрать.
    conjugation!("разогнать", 8, "~о~~ать", [aspect: Perfective], like Разобрать;
    stem non_past_1_sg: "~~о~- like просмотреть";
    ),
    // Размять: 8 words (смять, измять, размять, подмять, вмять, обмять).
    conjugation!("размять", 8, "~~ять", [aspect: Perfective];
    stem non_past_1_sg: "~о~н- like перевернуть";
    stem past: "~~я- like раздуть";
    infinitive: "~~ять";
    ),
    // Столочься: 8 words (затолочься, потолочься, истолочься, дотолочься, утолочься, растолочься). Like Столочь with `~ь` after each pattern (`~я` after й, к, м, т, ь), except in 1 cell: participle past.pass.
    conjugation!("столочься", 8, "~очь~я", [aspect: Perfective], like Столочь with "~ь", "~я" after "йкмть";
    participle: _, _, _, derived;
    ),
    // Разреветься: 8 words (выреветься, нареветься, обреветься, прореветься, разреветься, изреветься). Like Реветь with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.act, gerund pres, gerund past.
    conjugation!("разреветься", 8, "~еть~я", [aspect: Perfective], like Реветь with "~ь", "~я" after "йлмть";
    participle: derived, _, _, _;
    gerund: derived, "~евши~ь";
    ),
    // Выпариться: 8 words (закупориться, выпариться, замусориться, умайориться, откупориться, раскупориться). Like Закупорить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: imperative sg, participle past.pass, gerund past.
    conjugation!("выпариться", 8, "~ить~я", [aspect: Perfective], like Закупорить with "~ь", "~я" after "йлмть";
    imperative: "~ь~я|~и~ь", _;
    participle: _, _, _, derived;
    gerund: _, "~я~ь|~ивши~ь";
    ),
    // Отсвистеться: 8 words (насвистеться, рассвистеться, пересвистеться, свистеться, высвистеться, досвистеться). Like Распуститься, except in 1 cell: infinitive.
    conjugation!("отсвистеться", 8, "~~теться", like Распуститься;
    stem past: "~~те- like распуститься";
    infinitive: "~~теться";
    ),
    // Угрестись: 8 words (грестись, огрестись, догрестись, угрестись, погрестись, загрестись). Like Отгрестись, except in 3 cells: participle pres.act, gerund pres, gerund past.
    conjugation!("угрестись", 8, "~е~тись", like Отгрестись;
    participle: "~ебущий~я", _, _, _;
    gerund: "~ебя~ь", "~ёбши~ь";
    ),
    // Обойтись: 8 words (найтись, прийтись, обойтись, пройтись, разойтись, сойтись). Like Зайти with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("обойтись", 8, "~йти~ь", [aspect: Perfective], like Зайти with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~шедши~ь";
    ),
    // Разогнаться: 8 words (отозваться, разогнаться, взогнаться, вогнаться, обозваться, отогнаться). Like Разогнать with `~я` after each pattern (`~ь` after а, е, и, ю), except in 4 cells: past n, past pl, participle past.pass, gerund past.
    conjugation!("разогнаться", 8, "~о~~ать~я", [aspect: Perfective], like Разогнать with "~я", "~ь" after "аеию";
    past: _, _, "~о~~ало~ь|~о~~ало~ь", "~о~~али~ь|~о~~али~ь";
    participle: _, _, _, derived;
    gerund: _, "~о~~авши~ь";
    ),
    // Выклевать: 8 words (выклевать, выплевать, выблевать, вымалевать, заштемпелевать, перештемпелевать). Like Отвоевать, except in 3 cells: participle pres.act, participle pres.pass, gerund pres.
    conjugation!("выклевать", 8, "~евать", [aspect: Perfective], like Отвоевать;
    stem past: "~ева- like играть";
    participle: derived, _, derived, _;
    gerund: derived, _;
    ),
    // Стоить: 7 words (драить, надраить, выдраить, задраить, отдраить, пришпорить). Like Ударить, except in 2 cells: imperative sg, imperative pl.
    conjugation!("стоить", 7, "~ить", like Ударить;
    imperative: "~й", "~йте";
    ),
    // Потчевать: 7 words (оттушевать, перетанцевать, развальцевать, растушевать, стушевать, вытушевать). Like Станцевать.
    conjugation!("потчевать", 7, "~евать", [aspect: Perfective], like Станцевать;
    stem past: "~ева- like играть";
    ),
    // Выпить: 7 words (выпить, вышить, вылить, подвыпить, вывить, повыбить). Like Забить, except in 6 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, participle pres.act, gerund pres.
    conjugation!("выпить", 7, "~ить", [aspect: Perfective], like Забить;
    non_past_1: _, "~ьем";
    non_past_2: "~ьешь", "~ьете";
    non_past_3: "~ьет", _;
    participle: derived, _, _, _;
    gerund: derived, _;
    ),
    // Нашептать: 7 words (шептать, прошептать, зашептать, нашептать, пошептать, перешептать).
    conjugation!("нашептать", 7, "~е~тать";
    stem non_past_1_sg: "~е~ч- like топтать";
    infinitive: "~е~тать";
    past: "~е~тал", "~е~тала", "~е~тало", "~е~тали";
    participle: _, "~е~тавший", _, "~ё~танный";
    gerund: _, "~е~тав|~е~тавши";
    ),
    // Закупорить: 7 words (выверить, закупорить, вызволить, расстопорить, застопорить, заякорить). Like Ударить, except in 4 cells: imperative sg, participle pres.act, participle pres.pass, gerund pres.
    conjugation!("закупорить", 7, "~ить", [aspect: Perfective], like Ударить;
    imperative: "~и|~ь", _;
    participle: derived, _, derived, _;
    gerund: derived, _;
    ),
    // Смяться: 7 words (измяться, смяться, размяться, обмяться, подмяться, поизмяться). Like Размять with `~ь` after each pattern (`~я` after й, л, т, ь), except in 3 cells: non_past_1 pl, participle past.pass, gerund past.
    conjugation!("смяться", 7, "~~ять~я", [aspect: Perfective], like Размять with "~ь", "~я" after "йлть";
    non_past_1: _, "~омнё~~я";
    participle: _, _, _, derived;
    gerund: _, "~~явши~ь";
    ),
    // Осмеять: 7 words (осмеять, засмеять, обсмеять, пересмеять, просмеять, ссять). Like Развеять, except in 7 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, participle pres.act, participle pres.pass, ….
    conjugation!("осмеять", 7, "~ять", like Развеять;
    non_past_1: _, "~ём";
    non_past_2: "~ёшь", "~ёте";
    non_past_3: "~ёт", _;
    participle: derived, _, derived, _;
    gerund: derived, _;
    ),
    // Залгаться: 7 words (залгаться, изолгаться, отолгаться, оболгаться, разолгаться, налгаться). Like Налгать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("залгаться", 7, "~гать~я", [aspect: Perfective], like Налгать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~гавши~ь";
    ),
    // Процвесть: 7 words (месть, приплесть, приобресть, выцвесть, выгнесть, процвесть). Like Изобрести, except in 2 cells: infinitive, gerund past.
    conjugation!("процвесть", 7, "~есть", like Изобрести;
    infinitive: "~есть";
    gerund: _, "~етя";
    ),
    // Произвести: 7 words (произвести, извести, развести, соблюсти, возвести, воспроизвести). Like Грясти with `ˇ` after each pattern, except in 3 cells: participle pres.act, gerund pres, gerund past.
    conjugation!("произвести", 7, "~стиˇ", [aspect: Perfective], like Грясти with "ˇ";
    participle: derived, _, _, _;
    gerund: derived, "~дяˇ";
    ),
    // Поколебать: 7 words (колебать, поколебать, заколебать, зыбать, выщипать, разорать). Like Щипать, except in 2 cells: participle pres.pass, participle past.pass.
    conjugation!("поколебать", 7, "~ать", like Щипать;
    participle: _, _, "~лемый", "~ленный";
    ),
    // Измождать: 7 words (искажать, возвращать, извращать, изнемождать, измождать, повозвращать).
    conjugation!("измождать", 7, "~ать";
    stem non_past_1_sg: "~а- like играть";
    infinitive: "~ать";
    past: "~ал", "~ала", "~ало", "~али";
    participle: _, "~авший", _, "~ённый";
    gerund: _, "~ав|~авши";
    ),
    // Стонать: 6 words (жаждать, высрать, возжаждать, страждать, кровожаждать, состраждать). Like Вырвать, except in 3 cells: participle pres.act, participle past.pass, gerund pres.
    conjugation!("стонать", 6, "~ать", like Вырвать;
    participle: "~ущий", _, _, derived;
    gerund: "~ая", _;
    ),
    // Достичь: 6 words (достичь, постичь, настичь, застичь, перестичь, пристичь).
    conjugation!("достичь", 6, "~чь", [aspect: Perfective];
    stem non_past_1_sg: "~гн- like заглохнуть";
    stem past: "~г- like заглохнуть";
    infinitive: "~чь";
    ),
    // Разжечь: 6 words (сжечь, поджечь, отжечь, обжечь, разжечь, изжечь).
    conjugation!("разжечь", 6, "~~ечь", [aspect: Perfective];
    stem non_past_1_sg: "~о~- like сопрячь";
    infinitive: "~~ечь";
    past: "~~ёг", "~о~гла", "~о~гло", "~о~гли";
    participle: _, "~~ёгший", _, "~о~жённый";
    gerund: _, "~~ёгши";
    ),
    // Вынести: 6 words (вынести, выпасти, вытрясти, повывезти, повынести, повытрясти). Like Лезть, except in 5 cells: infinitive, participle pres.act, participle past.pass, gerund pres, gerund past.
    conjugation!("вынести", 6, "~ти", [aspect: Perfective], like Лезть;
    stem non_past_1_sg: "~- like заглохнуть";
    infinitive: "~ти";
    participle: derived, _, _, "~енный";
    gerund: derived, "~я";
    ),
    // Прятаться: 6 words (прятаться, спрятаться, припрятаться, упрятаться, напрятаться, попрятаться). Like Топтать with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 4 cells: imperative sg, imperative pl, participle past.pass, gerund past.
    conjugation!("прятаться", 6, "~тать~я", like Топтать with "~я", "~ь" after "аеиоу";
    imperative: "~чь~я", "~чьте~ь";
    participle: _, _, _, derived;
    gerund: _, "~тавши~ь";
    ),
    // Сжаться: 6 words (сжаться, вжаться, отжаться, обжаться, поджаться, разжаться). Like Отжать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("сжаться", 6, "~~ать~я", [aspect: Perfective], like Отжать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~~авши~ь";
    ),
    // Реветь: 6 words (реветь, взреветь, зареветь, пореветь, прореветь, простреть). Like Засосать, except in 2 cells: infinitive, participle past.pass.
    conjugation!("реветь", 6, "~еть", like Засосать;
    stem past: "~е- like прошипеть";
    infinitive: "~еть";
    participle: _, _, _, derived;
    ),
    // Соваться: 6 words (коваться, основаться, соваться, подковаться, вковаться, рассоваться). Like Сковать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("соваться", 6, "~овать~я", like Сковать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~овавши~ь";
    ),
    // Выпасть: 6 words (выпасть, выкрасть, выпрясть, повыпасть, выкласть, повыкрасть). Like Пасть, except in 3 cells: participle pres.act, participle pres.pass, gerund pres.
    conjugation!("выпасть", 6, "~сть", [aspect: Perfective], like Пасть;
    stem non_past_1_sg: "~д- like заглохнуть";
    participle: derived, _, derived, _;
    gerund: derived, _;
    ),
    // Исторгнуть: 6 words (ниспровергнуть, исторгнуть, разверзнуть, отверзнуть, нисповергнуть, развергнуть). Like Заглохнуть, except in 2 cells: past m, gerund past.
    conjugation!("исторгнуть", 6, "~нуть", [aspect: Perfective], like Заглохнуть;
    past: derived, _, _, _;
    gerund: _, "~ши|~нув|~нувши";
    ),
    // Налгать: 6 words (солгать, налгать, оболгать, прилгать, полгать, перелгать). Like Сопрячь, except in 1 cell: infinitive.
    conjugation!("налгать", 6, "~гать", [aspect: Perfective], like Сопрячь;
    stem past: "~га- like играть";
    infinitive: "~гать";
    ),
    // Исхлестаться: 6 words (насвистаться, рассвистаться, хвостаться, расхлестаться, исхлестаться, нахлестаться). Like Плескаться, except in 1 cell: infinitive.
    conjugation!("исхлестаться", 6, "~~таться", like Плескаться;
    stem past: "~~та- like распуститься";
    infinitive: "~~таться";
    ),
    // Насытиться: 6 words (насытиться, пресытиться, пересытиться, похититься, ухититься, сытиться). Like Насытить with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("насытиться", 6, "~тить~я", like Насытить with "~ь", "~я" after "йлмть";
    participle: _, _, derived, derived;
    gerund: _, "~тивши~ь";
    ),
    // Грясти: 6 words (вести, блюсти, брести, грясти, ебсти, густи). Like Пасть, except in 5 cells: infinitive, participle past.act, participle pres.pass, participle past.pass, gerund past.
    conjugation!("грясти", 6, "~сти", [aspect: Imperfective], like Пасть;
    infinitive: "~сти";
    participle: _, "~дший", derived, "~дённый";
    gerund: _, "~дши";
    ),
    // Обидеть: 6 words (обидеть, высидеть, изобидеть, разобидеть, забидеть, пообидеть). Like Пересидеть, except in 2 cells: imperative sg, imperative pl.
    conjugation!("обидеть", 6, "~деть", [aspect: Perfective], like Пересидеть;
    imperative: "~дь", "~дьте";
    ),
    // Замереть: 6 words (запереть, умереть, помереть, замереть, примереть, позапереть). Like Затереть.
    conjugation!("замереть", 6, "~е~еть", [aspect: Perfective], like Затереть;
    stem past: "~е~- like замереть";
    ),
    // Мочься: 6 words (разнемочься, выпрячься, выстричься, мочься, занемочься, перемочься). Like Помочь with `~ь` after each pattern (`~я` after г, й, м, т, ь), except in 2 cells: participle pres.act, participle past.pass.
    conjugation!("мочься", 6, "~чь~я", like Помочь with "~ь", "~я" after "гймть";
    participle: derived, _, _, derived;
    ),
    // Проскочить: 6 words (корчить, скорчить, перчить, вывершить, поперчить, выкорчить). Like Морщить.
    conjugation!("проскочить", 6, "~ить", like Морщить;
    stem non_past_1_sg: "~- like стучать";
    ),
    // Захотеть: 6 words (хотеть, захотеть, расхотеть, перехотеть, отхотеть, похотеть). Like Бухтеть, except in 6 cells: non_past_2 sg, non_past_3 sg, participle pres.act, participle pres.pass, participle past.pass, gerund pres.
    conjugation!("захотеть", 6, "~теть", like Бухтеть;
    non_past_2: "~чешь", _;
    non_past_3: "~чет", _;
    participle: derived, _, derived, derived;
    gerund: derived, _;
    ),
    // Хотеться: 6 words (хотеться, захотеться, расхотеться, перехотеться, отхотеться, похотеться). Like Захотеть with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 1 cell: gerund past.
    conjugation!("хотеться", 6, "~теть~я", like Захотеть with "~ь", "~я" after "йлмть";
    gerund: _, "~тевши~ь";
    ),
    // Висеть: 5 words (висеть, зависеть, повисеть, перевисеть, провисеть). Like Сносить, except in 3 cells: infinitive, participle pres.pass, participle past.pass.
    conjugation!("висеть", 5, "~сеть", like Сносить;
    stem past: "~се- like прошипеть";
    infinitive: "~сеть";
    participle: _, _, derived, derived;
    ),
    // Морщиться: 5 words (таращиться, морщиться, поморщиться, сморщиться, упорядочиться). Like Морщить with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 3 cells: participle pres.pass, participle past.pass, gerund past.
    conjugation!("морщиться", 5, "~ить~я", like Морщить with "~я", "~ь" after "аеиоу";
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь";
    ),
    // Отжать: 5 words (сжать, обжать, разжать, отжать, вжать). Like Загнать.
    conjugation!("отжать", 5, "~~ать", [aspect: Perfective], like Загнать;
    stem non_past_1_sg: "~о~м- like перевернуть";
    stem past: "~~а- like раздуть";
    ),
    // Измыслить: 5 words (злоумыслить, умыслить, замыслить, измыслить, вымыслить).
    conjugation!("измыслить", 5, "~с~ить", [aspect: Perfective];
    stem non_past_1_sg: "~с~- like просмотреть";
    infinitive: "~с~ить";
    past: "~с~ил", "~с~ила", "~с~ило", "~с~или";
    participle: _, "~с~ивший", _, "~ш~енный";
    gerund: _, "~с~ив|~с~ивши";
    ),
    // Выставиться: 5 words (понадобиться, осведомиться, выставиться, занадобиться, уведомиться). Like Выставить with `~я` after each pattern (`~ь` after а, е, и, о, ю), except in 2 cells: participle past.pass, gerund past.
    conjugation!("выставиться", 5, "~ить~я", [aspect: Perfective], like Выставить with "~я", "~ь" after "аеиою";
    participle: _, _, _, derived;
    gerund: _, "~ивши~ь";
    ),
    // Выставить: 5 words (выставить, выправить, осведомить, уведомить, предуведомить). Like Закупорить, except in 2 cells: non_past_1 sg, participle past.pass.
    conjugation!("выставить", 5, "~ить", [aspect: Perfective], like Закупорить;
    non_past_1: "~лю", _;
    participle: _, _, _, "~ленный";
    ),
    // Изъять: 5 words (подъять, изъять, разъять, отъять, съять).
    conjugation!("изъять", 5, "~ъять", [aspect: Perfective];
    stem non_past_1_sg: "~ым- like заглохнуть";
    stem past: "~ъя- like раздуть";
    infinitive: "~ъять";
    ),
    // Выдвинуться: 5 words (высунуться, выдвинуться, грянуться, откашлянуться, самовыдвинуться). Like Подкинуть with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 3 cells: imperative sg, participle past.pass, gerund past.
    conjugation!("выдвинуться", 5, "~уть~я", [aspect: Perfective], like Подкинуть with "~я", "~ь" after "аеиоу";
    imperative: "~и~ь", _;
    participle: _, _, _, derived;
    gerund: _, "~увши~ь";
    ),
    // Хлестать: 5 words (хлестать, нахлестать, похлестать, расхлестать, захлестать). Like Расплескать, except in 9 cells: infinitive, past m, past f, past n, past pl, participle past.act, ….
    conjugation!("хлестать", 5, "~естать", like Расплескать;
    infinitive: "~естать";
    past: "~естал", "~естала", "~естало", "~естали";
    participle: _, "~еставший", derived, "~ёстанный";
    gerund: _, "~естав|~еставши";
    ),
    // Плестись: 5 words (плестись, местись, сместись, цвестись, гнестись). Like Сплестись, except in 3 cells: participle pres.act, gerund pres, gerund past.
    conjugation!("плестись", 5, "~е~тись", like Сплестись;
    participle: "~етущий~я", _, _, _;
    gerund: "~етя~ь", "~ётши~ь";
    ),
    // Рассесться: 5 words (рассесться, осесться, ссесться, надсесться, обсесться). Like Разреветься, except in 9 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, ….
    conjugation!("рассесться", 5, "~е~ться", [aspect: Perfective], like Разреветься;
    infinitive: "~е~ться";
    non_past_1: "~яду~ь", "~ядем~я";
    non_past_2: "~ядешь~я", "~ядете~ь";
    non_past_3: "~ядет~я", "~ядут~я";
    imperative: "~ядь~я", "~ядьте~ь";
    ),
    // Обжечься: 5 words (обжечься, разжечься, поджечься, сжечься, изжечься). Like Разжечь with `~ь` after each pattern (`~я` after г, й, м, т, ь), except in 1 cell: participle past.pass.
    conjugation!("обжечься", 5, "~~ечь~я", [aspect: Perfective], like Разжечь with "~ь", "~я" after "гймть";
    participle: _, _, _, derived;
    ),
    // Волгнуть: 5 words (волгнуть, брюзгнуть, горкнуть, грузнуть, осмеркнуть). Like Меркнуть, except in 1 cell: past m.
    conjugation!("волгнуть", 5, "~нуть", like Меркнуть;
    past: "~нул", _, _, _;
    ),
    // Стлаться: 5 words (стлаться, подостлаться, постлаться, простлаться, устлаться). Like Застлать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 4 cells: participle pres.act, participle past.pass, gerund pres, gerund past.
    conjugation!("стлаться", 5, "~~ать~я", like Застлать with "~ь", "~я" after "йлмть";
    participle: "~е~ющий~я", _, _, derived;
    gerund: "~е~я~ь", "~~авши~ь";
    ),
    // Распоясаться: 5 words (распоясаться, выплясаться, подпоясаться, вытесаться, опоясаться). Like Чесаться, except in 4 cells: imperative sg, imperative pl, participle pres.act, gerund pres.
    conjugation!("распоясаться", 5, "~~аться", [aspect: Perfective], like Чесаться;
    imperative: "~шь~я", "~шьте~ь";
    participle: derived, _, _, _;
    gerund: derived, _;
    ),
    // Ссаться: 5 words (уссаться, обоссаться, ссаться, сцаться, обосцаться). Like Зассать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 4 cells: participle pres.act, participle past.pass, gerund pres, gerund past.
    conjugation!("ссаться", 5, "~ать~я", like Зассать with "~ь", "~я" after "йлмть";
    participle: "~ущий~я", _, _, derived;
    gerund: "~а~ь", "~авши~ь";
    ),
    // Срастись: 5 words (разрастись, срастись, зарастись, врастись, растись). Like Дорасти with `~ь` after each pattern (`~я` after ~, й, м, т, ь).
    conjugation!("срастись", 5, "~а~ти~ь", like Дорасти with "~ь", "~я" after "~ймть";
    ),
    // Выбрать: 5 words (выбрать, выдрать, перевыбрать, повыдрать, повыбрать). Like Вырвать with `ˇ` after each pattern.
    conjugation!("выбрать", 5, "~атьˇ", [aspect: Perfective], like Вырвать with "ˇ";
    ),
    // Выплести: 5 words (выцвести, выплести, повыцвести, мясти, выгнести). Like Зачесть, except in 4 cells: infinitive, past m, participle past.pass, gerund past.
    conjugation!("выплести", 5, "~сти", like Зачесть;
    stem non_past_1_sg: "~т- like заглохнуть";
    infinitive: "~сти";
    past: "~л", _, _, _;
    participle: _, _, _, "~тенный";
    gerund: _, "~тя";
    ),
    // Блюстись: 5 words (вестись, соблюстись, ебстись, блюстись, поебстись). Like Распасться, except in 3 cells: infinitive, participle past.act, gerund past.
    conjugation!("блюстись", 5, "~~тись", like Распасться;
    infinitive: "~~тись";
    participle: _, "~дший~я", _, _;
    gerund: _, "~дши~ь";
    ),
    // Помочь: 5 words (выжечь, выстричь, выпрячь, вылечь, повыжечь). Like Постричь, except in 4 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg.
    conjugation!("помочь", 5, "~чь", [aspect: Perfective], like Постричь;
    non_past_1: _, "~жем";
    non_past_2: "~жешь", "~жете";
    non_past_3: "~жет", _;
    ),
    // Пробежаться: 5 words (разбежаться, пробежаться, поразбежаться, бежаться, оббежаться).
    conjugation!("пробежаться", 5, "~жать~я";
    infinitive: "~жать~я";
    non_past_1: "~гу~ь", "~жим~я";
    non_past_2: "~жишь~я", "~жите~ь";
    non_past_3: "~жит~я", "~гут~я";
    past: "~жал~я", "~жала~ь", "~жало~ь", "~жали~ь";
    imperative: "~ги~ь", "~гите~ь";
    participle: _, "~жавший~я", _, _;
    gerund: _, "~жавши~ь";
    ),
    // Пролежать: 5 words (полежать, пролежать, возлежать, отлежать, облежать). Like Взъебать.
    conjugation!("пролежать", 5, "~е~ать", like Взъебать;
    stem non_past_1_sg: "~е~- like стучать";
    ),
    // Изныть: 4 words (повыть, поныть, провыть, проныть). Like Играть with `ˇ` after each pattern.
    conjugation!("изныть", 4, "~тьˇ", [aspect: Perfective], like Играть with "ˇ";
    ),
    // Служить: 4 words (брезжить, забрезжить, раздребезжить, пошебуршить). Like Проскочить, except in 1 cell: participle past.pass.
    conjugation!("служить", 4, "~ить", like Проскочить;
    participle: _, _, _, "~ённый";
    ),
    // Принять: 4 words (принять, воспринять, предпринять, напринять).
    conjugation!("принять", 4, "~нять", [aspect: Perfective];
    stem non_past_1_sg: "~м- like заглохнуть";
    stem past: "~ня- like раздуть";
    infinitive: "~нять";
    ),
    // Высечь: 4 words (высечь, вытечь, выволочь, выпечь). Like Обволочь, except in 6 cells: non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, participle pres.act, participle past.pass.
    conjugation!("высечь", 4, "~чь", [aspect: Perfective], like Обволочь;
    non_past_1: _, "~чем";
    non_past_2: "~чешь", "~чете";
    non_past_3: "~чет", _;
    participle: derived, _, _, "~ченный";
    ),
    // Напрячь: 4 words (запрячь, напрячь, распрячь, впрячь).
    conjugation!("напрячь", 4, "~ячь", [aspect: Perfective];
    stem non_past_1_sg: "~я- like сопрячь";
    infinitive: "~ячь";
    past: "~ёг|~яг", "~ягла", "~ягло", "~ягли";
    participle: _, "~ягший", _, "~яжённый";
    gerund: _, "~ягши";
    ),
    // Выдвинуть: 4 words (выдвинуть, высунуть, кашлянуть, выплюнуть). Like Подкинуть, except in 1 cell: imperative sg.
    conjugation!("выдвинуть", 4, "~уть", [aspect: Perfective], like Подкинуть;
    imperative: "~и|~ь", _;
    ),
    // Разъехаться: 4 words (съехаться, разъехаться, подъехаться, ехаться). Like Поехать with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 1 cell: gerund past.
    conjugation!("разъехаться", 4, "~хать~я", like Поехать with "~я", "~ь" after "аеиоу";
    gerund: _, "~хавши~ь";
    ),
    // Вынестись: 4 words (вынестись, вывезтись, вытрястись, отверзтись). Like Вынести with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 1 cell: participle past.pass.
    conjugation!("вынестись", 4, "~ти~ь", [aspect: Perfective], like Вынести with "~ь", "~я" after "~ймть";
    participle: _, _, _, derived;
    ),
    // Истереть: 4 words (растереть, распереть, истереть, поистереть).
    conjugation!("истереть", 4, "~с~е~еть", [aspect: Perfective];
    stem non_past_1_sg: "~зо~~- like перевернуть";
    infinitive: "~с~е~еть";
    past: "~с~ё~", "~с~ё~ла", "~с~ё~ло", "~с~ё~ли";
    participle: _, "~с~ё~ший", _, "~с~ё~тый";
    gerund: _, "~с~е~ев|~с~ё~ши";
    ),
    // Зачертить: 4 words (вкатить, вскатить, докатить, зачертить). Like Хватить, except in 4 cells: participle pres.act, participle pres.pass, participle past.pass, gerund pres.
    conjugation!("зачертить", 4, "~тить", [aspect: Perfective], like Хватить;
    participle: derived, _, derived, "~танный";
    gerund: derived, _;
    ),
    // Вывиться: 4 words (вылиться, выпиться, вывиться, повыбиться). Like Выпить with `~я` after each pattern (`~ь` after а, е, и, о, ю), except in 3 cells: non_past_2 pl, participle past.pass, gerund past.
    conjugation!("вывиться", 4, "~ить~я", [aspect: Perfective], like Выпить with "~я", "~ь" after "аеиою";
    non_past_2: _, "~ейте~ь";
    participle: _, _, _, derived;
    gerund: _, "~ивши~ь";
    ),
    // Трепетаться: 4 words (вострепетаться, трепетаться, оклеветаться, затрепетаться). Like Трепетать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 1 cell: gerund past.
    conjugation!("трепетаться", 4, "~тать~я", like Трепетать with "~ь", "~я" after "йлмть";
    gerund: _, "~тавши~ь";
    ),
    // Растереться: 4 words (растереться, истереться, поистереться, распереться). Like Истереть with `~ь` after each pattern (`~я` after ~, й, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("растереться", 4, "~с~е~еть~я", [aspect: Perfective], like Истереть with "~ь", "~я" after "~ймть";
    participle: _, _, _, derived;
    gerund: _, "~с~ё~ши~ь";
    ),
    // Выползти: 4 words (выползти, повылезти, повыползти, выебти). Like Вынести.
    conjugation!("выползти", 4, "~ти", [aspect: Perfective], like Вынести;
    stem past: "~- like грызть";
    ),
    // Доебсти: 4 words (уебсти, выебсти, поебсти, доебсти). Like Снести, except in 2 cells: infinitive, gerund past.
    conjugation!("доебсти", 4, "~е~сти", [aspect: Perfective], like Снести;
    infinitive: "~е~сти";
    gerund: _, "~ё~ши";
    ),
    // Изыти: 4 words (повыйти, снити, изыти, внити). Like Выпасть, except in 8 cells: infinitive, past m, past f, past n, past pl, participle past.act, ….
    conjugation!("изыти", 4, "~ти", [aspect: Perfective], like Выпасть;
    infinitive: "~ти";
    past: "~шел", "~шла", "~шло", "~шли";
    participle: _, "~шедший", _, derived;
    gerund: _, "~дя";
    ),
    // Высвободить: 4 words (вынудить, высвободить, выродить, занудить). Like Разводить, except in 4 cells: participle pres.act, participle pres.pass, participle past.pass, gerund pres.
    conjugation!("высвободить", 4, "~дить", [aspect: Perfective], like Разводить;
    participle: derived, _, derived, "~жденный";
    gerund: derived, _;
    ),
    // Вырасти: 3 words (вырасти, повырасти, подвырасти). Like Дорасти, except in 2 cells: participle pres.act, gerund pres.
    conjugation!("вырасти", 3, "~а~ти", [aspect: Perfective], like Дорасти;
    stem non_past_1_sg: "~а~т- like заглохнуть";
    participle: derived, _, _, _;
    gerund: derived, _;
    ),
    // Начаться: 3 words (начаться, початься, зачаться). Like Почать with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("начаться", 3, "~ать~я", [aspect: Perfective], like Почать with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~авши~ь";
    ),
    // Выпереть: 3 words (вытереть, выпереть, повымереть). Like Замереть, except in 1 cell: gerund past.
    conjugation!("выпереть", 3, "~е~еть", [aspect: Perfective], like Замереть;
    stem non_past_1_sg: "~~- like заглохнуть";
    gerund: _, "~е~ев|~е~ши";
    ),
    // Опоясать: 3 words (опоясать, запоясать, распоясать). Like Выписать, except in 2 cells: participle pres.act, gerund pres.
    conjugation!("опоясать", 3, "~сать", [aspect: Perfective], like Выписать;
    stem non_past_1_sg: "~ш- like подкинуть";
    participle: derived, _, _, _;
    gerund: derived, _;
    ),
    // Вянуть: 3 words (вянуть, завянуть, увянуть). Like Стынуть, except in 2 cells: participle past.act, gerund past.
    conjugation!("вянуть", 3, "~нуть", like Стынуть;
    participle: _, "~нувший", _, _;
    gerund: _, "~нув|~нувши";
    ),
    // Заклясть: 3 words (проклясть, клясть, заклясть). Like Помять, except in 2 cells: infinitive, participle pres.pass.
    conjugation!("заклясть", 3, "~сть", like Помять;
    stem past: "~- like раздуть";
    infinitive: "~сть";
    participle: _, _, "~нимый", _;
    ),
    // Клясться: 3 words (клясться, поклясться, заклясться). Like Мяться, except in 9 cells: infinitive, past m, past f, past n, past pl, participle pres.act, ….
    conjugation!("клясться", 3, "~~ться", like Мяться;
    infinitive: "~~ться";
    past: "~л~я|~л~я", "~ла~ь", "~ло~ь|~ло~ь", "~ли~ь|~ли~ь";
    participle: "~нущий~я", "~вший~я", _, _;
    gerund: "~ня~ь", "~вши~ь";
    ),
    // Приняться: 3 words (приняться, восприняться, предприняться). Like Принять with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("приняться", 3, "~нять~я", [aspect: Perfective], like Принять with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~нявши~ь";
    ),
    // Вывести: 3 words (вывести, выбрести, повывести). Like Выпасть, except in 3 cells: infinitive, participle past.act, gerund past.
    conjugation!("вывести", 3, "~сти", [aspect: Perfective], like Выпасть;
    infinitive: "~сти";
    participle: _, "~дший", _, _;
    gerund: _, "~дя";
    ),
    // Выбраться: 3 words (выбраться, выдраться, повыбраться). Like Застлать with `~я` after each pattern (`~ь` after а, е, и, о), except in 4 cells: non_past_1 sg, non_past_3 pl, participle past.pass, gerund past.
    conjugation!("выбраться", 3, "~~ать~я", [aspect: Perfective], like Застлать with "~я", "~ь" after "аеио";
    non_past_1: "~е~у~ь", _;
    non_past_3: _, "~е~ут~я";
    participle: _, _, _, derived;
    gerund: _, "~~авши~ь";
    ),
    // Счесть: 3 words (счесть, обчесть, отчесть).
    conjugation!("счесть", 3, "~~есть", [aspect: Perfective];
    stem non_past_1_sg: "~о~т- like перевернуть";
    infinitive: "~~есть";
    past: "~~ёл", "~о~ла", "~о~ло", "~о~ли";
    participle: _, _, _, "~о~тённый";
    gerund: _, "~о~тя|~~ётши";
    ),
    // Внимать: 3 words (внимать, приимать, предприимать).
    conjugation!("внимать", 3, "~и~ать", [aspect: Imperfective];
    infinitive: "~и~ать";
    non_past_1: "~е~лю|~е~лю|~и~аю", "~е~лем|~и~аем";
    non_past_2: "~е~лешь|~и~аешь", "~е~лете|~и~аете";
    non_past_3: "~е~лет|~и~ает", "~е~лют|~и~ают";
    past: "~и~ал", "~и~ала", "~и~ало", "~и~али";
    imperative: "~е~ли|~е~ли|~и~ай", "~е~лите|~е~лите|~и~айте";
    participle: "~е~лющий|~и~ающий", "~и~авший", "~е~лемый|~и~аемый", "~е~ленный";
    gerund: "~е~ля|~е~ля|~и~ая", "~и~ав|~и~авши";
    ),
    // Обмереть: 3 words (отпереть, обмереть, отмереть). Like Стереть.
    conjugation!("обмереть", 3, "~~е~еть", [aspect: Perfective], like Стереть;
    stem past: "~~е~- like обмереть";
    ),
    // Понудить: 3 words (принудить, понудить, попринудить). Like Высвободить, except in 3 cells: imperative sg, imperative pl, participle past.pass.
    conjugation!("понудить", 3, "~дить", [aspect: Perfective], like Высвободить;
    imperative: "~дь", "~дьте";
    participle: _, _, _, "~ждённый";
    ),
    // Одолеть: 3 words (одолеть, запечатлеть, отпечатлеть). Like Просмотреть, except in 9 cells: non_past_1 sg, non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, non_past_3 pl, ….
    conjugation!("одолеть", 3, "~еть", [aspect: Perfective], like Просмотреть;
    non_past_1: "~ею", "~еем";
    non_past_2: "~еешь", "~еете";
    non_past_3: "~еет", "~еют";
    imperative: "~ей", "~ейте";
    participle: _, _, _, "~ённый";
    ),
    // Отозвать: 3 words (отозвать, обозвать, подозвать). Like Разогнать.
    conjugation!("отозвать", 3, "~о~~ать", [aspect: Perfective], like Разогнать;
    stem non_past_1_sg: "~~о~- like перевернуть";
    ),
    // Помутить: 3 words (замутить, помутить, намутить). Like Зачертить, except in 1 cell: participle past.pass.
    conjugation!("помутить", 3, "~тить", [aspect: Perfective], like Зачертить;
    participle: _, _, _, "~тнённый";
    ),
    // Выгрести: 3 words (выгрести, выскрести, повыгрести).
    conjugation!("выгрести", 3, "~сти", [aspect: Perfective];
    stem non_past_1_sg: "~б- like заглохнуть";
    stem past: "~б- like грызть";
    infinitive: "~сти";
    ),
    // Приобрестись: 3 words (приобрестись, обрестись, вплестись). Like Сплестись, except in 1 cell: participle past.act.
    conjugation!("приобрестись", 3, "~е~тись", [aspect: Perfective], like Сплестись;
    participle: _, "~етший~я", _, _;
    ),
    // Уеть: 3 words (поеть, заеть, уеть). Like Грести, except in 3 cells: infinitive, participle pres.act, gerund pres.
    conjugation!("уеть", 3, "~еть", [aspect: Perfective], like Грести;
    infinitive: "~еть";
    participle: derived, _, _, _;
    gerund: derived, _;
    ),
    // Поулечься: 3 words (поулечься, разлечься, приулечься). Like Лечь with `ся` after each pattern (`сь` after а, е, и, о, у).
    conjugation!("поулечься", 3, "~ечься", [aspect: Perfective], like Лечь with "ся", "сь" after "аеиоу";
    ),
    // Осечься: 3 words (пересечься, осечься, сечься). Like Засечь with `~я` after each pattern (`~ь` after а, е, и, о, у), except in 1 cell: participle past.pass.
    conjugation!("осечься", 3, "~ечь~я", like Засечь with "~я", "~ь" after "аеиоу";
    participle: _, _, _, derived;
    ),
    // Наморщиться: 3 words (встопорщиться, наморщиться, изморщиться). Like Закупорить with `~я` after each pattern (`~ь` after а, е, и, о), except in 4 cells: non_past_1 sg, imperative sg, participle past.pass, gerund past.
    conjugation!("наморщиться", 3, "~ить~я", [aspect: Perfective], like Закупорить with "~я", "~ь" after "аеио";
    non_past_1: "~у~ь", _;
    imperative: "~ь~я|~и~ь", _;
    participle: _, _, _, derived;
    gerund: _, "~ивши~ь";
    ),
    // Чтиться: 3 words (чтиться, почтиться, узриться). Like Палить with `~я` after each pattern (`~ь` after а, е, и, о, я), except in 4 cells: non_past_1 sg, participle pres.pass, participle past.pass, gerund past.
    conjugation!("чтиться", 3, "~ить~я", like Палить with "~я", "~ь" after "аеиоя";
    non_past_1: "~у~ь", _;
    participle: _, _, derived, derived;
    gerund: _, "~ивши~ь|~я~ь";
    ),
    // Взбресть: 3 words (взбресть, добресть, набресть). Like Развести, except in 3 cells: infinitive, participle past.pass, gerund past.
    conjugation!("взбресть", 3, "~есть", [aspect: Perfective], like Развести;
    infinitive: "~есть";
    participle: _, _, _, derived;
    gerund: _, "~едя";
    ),
    // Выпечься: 3 words (выволочься, выпечься, высечься). Like Высечь with `~ь` after each pattern (`~я` after й, к, м, т, ь), except in 1 cell: participle past.pass.
    conjugation!("выпечься", 3, "~чь~я", [aspect: Perfective], like Высечь with "~ь", "~я" after "йкмть";
    participle: _, _, _, derived;
    ),
    // Выместись: 3 words (мястись, выплестись, выместись). Like Зачесться, except in 7 cells: infinitive, non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, past m, ….
    conjugation!("выместись", 3, "~~тись", like Зачесться;
    infinitive: "~~тись";
    non_past_1: _, "~тем~я";
    non_past_2: "~тешь~я", "~тете~ь";
    non_past_3: "~тет~я", _;
    past: "~л~я", _, _, _;
    participle: _, "~тший~я", _, _;
    ),
    // Убечь: 3 words (убечь, избечь, побечь). Like Сберечь, except in 3 cells: participle pres.act, participle pres.pass, participle past.pass.
    conjugation!("убечь", 3, "~ечь", [aspect: Perfective], like Сберечь;
    stem non_past_1_sg: "~ег- like перевернуть";
    participle: derived, _, derived, derived;
    ),
    // Изъяться: 3 words (изъяться, разъяться, отъяться). Like Изъять with `~ь` after each pattern (`~я` after й, л, м, т, ь), except in 2 cells: participle past.pass, gerund past.
    conjugation!("изъяться", 3, "~ъять~я", [aspect: Perfective], like Изъять with "~ь", "~я" after "йлмть";
    participle: _, _, _, derived;
    gerund: _, "~ъявши~ь";
    ),
    // Испиться: 3 words (распиться, расшиться, испиться).
    conjugation!("испиться", 3, "~с~ить~я", [aspect: Perfective];
    infinitive: "~с~ить~я";
    non_past_1: "~зо~ью~ь", "~зо~ьём~я";
    non_past_2: "~зо~ьёшь~я", "~зо~ьёте~ь";
    non_past_3: "~зо~ьёт~я", "~зо~ьют~я";
    past: "~с~ил~я", "~с~ила~ь", "~с~ило~ь", "~с~или~ь";
    imperative: "~с~ей~я", "~с~ейте~ь";
    participle: _, "~с~ивший~я", _, _;
    gerund: _, "~с~ивши~ь";
    ),
    // Позаводить: 3 words (самовоспроизводить, напереводить, позаводить).
    conjugation!("позаводить", 3, "~одить", [aspect: Perfective];
    stem non_past_1_sg: "~о- like пересидеть";
    infinitive: "~одить";
    past: "~одил", "~одила", "~одило", "~одили";
    participle: _, "~одивший", _, "~едённый";
    gerund: _, "~одив|~одивши";
    ),
    // Закодить: 3 words (повыводить, закодить, накодить). Like Высвободить.
    conjugation!("закодить", 3, "~дить", [aspect: Perfective], like Высвободить;
    stem past: "~д- like ударить";
    ),
    // Харассить: 3 words (оглонассить, харассить, глонассить).
    conjugation!("харассить", 3, "~ссить";
    infinitive: "~ссить";
    non_past_1: "~шу", "~ссим";
    non_past_2: "~ссишь", "~ссите";
    non_past_3: "~ссит", "~ссят";
    past: "~ссил", "~ссила", "~ссило", "~ссили";
    imperative: "~ссь", "~ссьте";
    participle: "~ссящий", "~ссивший", "~ссимый", "~шенный";
    gerund: "~сся", "~ссив|~ссивши";
    ),
    // Рещи: 1 word (рещи). Like Обтечь, except in 7 cells: infinitive, non_past_1 sg, non_past_1 pl, non_past_2 sg, non_past_2 pl, non_past_3 sg, ….
    conjugation!("рещи", 1, "~ещи", like Обтечь;
    infinitive: "~ещи";
    non_past_1: derived, derived;
    non_past_2: derived, derived;
    non_past_3: derived, derived;
    ),
];
