//! A language's unsealed words, each in the tenth of its word family (see
//! [`crate::families`]): the hash of the family's smallest key, so a family
//! is never in two tenths. A grammar learns only from a [`Teach`], and only
//! a [`Corpus`] makes one: a word teaches iff its family is in the scope.

use crate::extract::{Lexeme, PosData};
use crate::families;
use crate::spec::{Language, PartOfSpeech};
use crate::{HashMap, HashSet, eval};
use std::marker::PhantomData;

/// Every unsealed word, with each key's family (its smallest key).
pub struct Corpus<'d> {
    data: &'d [PosData],
    family: HashMap<&'d str, &'d str>,
}

/// Words of one scope, per part of speech.
#[derive(Clone)]
pub struct Words<'c, Scope> {
    parts: Vec<Vec<&'c Lexeme>>,
    scope: PhantomData<Scope>,
}

#[derive(Clone)]
pub struct Teaching;
#[derive(Clone)]
pub struct HeldOut;
/// Words a grammar may learn from: what `marks` and `learn_part` take.
pub type Teach<'c> = Words<'c, Teaching>;
/// The dictionary's own words (main dump) a grammar is calibrated or scored
/// on: no learner takes one.
pub type Held<'c> = Words<'c, HeldOut>;

/// A word, for showing and counting (see [`Corpus::shown`]).
pub struct Shown<'c> {
    pub key: &'c str,
    pub lemma: &'c str,
    pub full: &'c str,
    pub cells: &'c [Vec<String>],
    pub main: bool,
    pub tenth: u64,
}

/// A small part's fold: the words it learns from, and those it asks with
/// their places in the part's asked words.
pub struct Fold<'c> {
    pub(crate) teach: Teach<'c>,
    pub(crate) asked: Vec<(usize, &'c Lexeme)>,
}

/// What a run scoring a tenth sees (made by [`Corpus::split`] only): every word it may, what it
/// learns from, its dev tenth's words (every edition's), and its own.
pub struct Views<'c> {
    all: Teach<'c>,
    train: Teach<'c>,
    dev: Held<'c>,
    test: Held<'c>,
}

/// A scored fit's fixed inputs and the marks model they make (see [`Views::fit`]).
pub struct Fit<'v, 'c, 's> {
    pub(crate) views: &'v Views<'c>,
    pub(crate) lang: &'v Language,
    pub(crate) orthography: flexion::Orthography<'s>,
    pub(crate) settings: crate::choose::Settings,
    pub(crate) marks: Option<crate::marks::LanguageMarks>,
}

/// The tenth a run scoring `test` fits its sharpness on: the next (the one
/// after, where that is [`eval::TEST`] and `test` isn't).
pub fn dev_of(test: u64) -> u64 {
    let dev = eval::dev_of(test);
    if dev == eval::TEST && test != eval::TEST {
        eval::dev_of(dev)
    } else {
        dev
    }
}

impl<'d> Corpus<'d> {
    /// `data`'s words, in the families its entries and link-only pages make.
    pub fn new(lang: &Language, data: &'d [PosData]) -> Result<Corpus<'d>, String> {
        let script = crate::script::Script::new(&lang.spelling);
        let family = families::families(lang, &script.orthography(), data)?.family;
        Ok(Corpus { data, family })
    }

    /// The `i`th part's words `views` may see, for showing and counting: no learner takes one.
    pub fn shown(&self, i: usize, views: &Views<'d>) -> impl Iterator<Item = Shown<'d>> {
        views.all.own(i).iter().map(|l| Shown {
            key: &l.key,
            lemma: &l.lemma,
            full: &l.full,
            cells: &l.cells,
            main: l.source == 0,
            tenth: self.tenth(l),
        })
    }

    /// A small part's folds: each family of `own` (each family tenth, where
    /// `own` has more than ten families) left out of `every`, with the places
    /// in `own` of its words; and whether a tenth was left out at a time.
    pub fn folds<'c>(&self, every: &Teach<'c>, own: &[&'c Lexeme]) -> (Vec<Fold<'c>>, bool) {
        let families: HashSet<&str> = own.iter().map(|l| self.family(l)).collect();
        let by_tenth = families.len() > 10;
        let fold = |l: &'c Lexeme| {
            (
                by_tenth.then(|| self.tenth(l)),
                (!by_tenth).then(|| self.family(l)),
            )
        };
        let mut folds: std::collections::BTreeMap<_, Vec<_>> = Default::default();
        for (i, &l) in own.iter().enumerate() {
            folds.entry(fold(l)).or_default().push((i, l));
        }
        let folds = (folds.into_iter())
            .map(|(f, asked)| Fold {
                teach: every.only(|l| fold(l) != f),
                asked,
            })
            .collect();
        (folds, by_tenth)
    }

    pub fn family<'a>(&'a self, l: &'a Lexeme) -> &'a str {
        self.family.get(l.key.as_str()).copied().unwrap_or(&l.key)
    }

    pub fn tenth(&self, l: &Lexeme) -> u64 {
        eval::bucket(self.family(l))
    }

    /// Whether a run scoring `test` may see `l` at all: not where another
    /// tenth than the READMEs' is scored and `l` is in theirs.
    fn visible(&self, test: u64, l: &Lexeme) -> bool {
        test == eval::TEST || self.tenth(l) != eval::TEST
    }

    fn pick<S>(&self, keep: impl Fn(&Lexeme) -> bool) -> Words<'d, S> {
        Words {
            parts: (self.data.iter())
                .map(|d| d.lexemes.iter().filter(|l| keep(l)).collect())
                .collect(),
            scope: PhantomData,
        }
    }

    /// Every word a run scoring `test` may see (the shipped grammar's: [`eval::TEST`]).
    pub fn all(&self, test: u64) -> Teach<'d> {
        self.pick(|l| self.visible(test, l))
    }

    /// The views of a run scoring tenth `test` (0 to 9).
    pub fn split(&self, test: u64) -> Result<Views<'d>, String> {
        if test >= 10 {
            return Err(format!("no tenth {test}"));
        }
        let dev = dev_of(test);
        let seen = |l: &Lexeme, t| self.tenth(l) == t && self.visible(test, l);
        Ok(Views {
            all: self.all(test),
            train: self.pick(|l| ![test, dev].contains(&self.tenth(l)) && self.visible(test, l)),
            dev: self.pick(|l| seen(l, dev)),
            test: self.pick(|l| seen(l, test) && l.source == 0),
        })
    }
}

impl<'c> Views<'c> {
    /// `part`'s dev words its sharpness is fitted on: the main dump's, with
    /// the host words whose key `part` has no word of in any edition.
    pub fn calibration(&self, lang: &Language, part: &PartOfSpeech) -> Vec<&'c Lexeme> {
        (self.dev.part(lang, part).into_iter())
            .filter(|l| l.source == 0)
            .collect()
    }

    pub fn all(&self) -> &Teach<'c> {
        &self.all
    }
    pub fn train(&self) -> &Teach<'c> {
        &self.train
    }
    pub fn test(&self) -> &Held<'c> {
        &self.test
    }
    /// The same views, learning from the training words `keep` keeps only.
    pub fn narrow(self, keep: impl Fn(&'c Lexeme) -> bool) -> Views<'c> {
        let train = self.train.only(keep);
        Views { train, ..self }
    }
    /// A scored fit: its marks model learned from the training words.
    pub fn fit<'v, 's>(
        &'v self,
        lang: &'v Language,
        orthography: flexion::Orthography<'s>,
        settings: crate::choose::Settings,
    ) -> Result<Fit<'v, 'c, 's>, String> {
        Ok(Fit {
            views: self,
            lang,
            orthography,
            settings,
            marks: crate::marks(lang, &orthography, &self.train, settings)?,
        })
    }
}

impl<'c, S> Words<'c, S> {
    /// The `i`th part of speech's own words.
    pub fn own(&self, i: usize) -> &[&'c Lexeme] {
        self.parts.get(i).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn parts(&self) -> &[Vec<&'c Lexeme>] {
        &self.parts
    }

    /// `part`'s words: its own and [`Words::host`].
    pub fn part(&self, lang: &Language, part: &PartOfSpeech) -> Vec<&'c Lexeme> {
        let own = lang.parts.iter().position(|p| p.name == part.name);
        let own = own.map_or(&[][..], |i| self.own(i));
        own.iter().copied().chain(self.host(lang, part)).collect()
    }

    /// The words of the part `part` learns from (see
    /// [`PartOfSpeech::learns_from`]) whose key it has no word of.
    pub fn host(&self, lang: &Language, part: &PartOfSpeech) -> Vec<&'c Lexeme> {
        let at = |name: &str| lang.parts.iter().position(|p| p.name == name);
        let Some(host) = part.learns_from.and_then(at) else {
            return Vec::new();
        };
        let own: HashSet<&str> = at(part.name)
            .map(|i| self.own(i).iter().map(|l| l.key.as_str()).collect())
            .unwrap_or_default();
        (self.own(host).iter().copied())
            .filter(|l| !own.contains(l.key.as_str()))
            .collect()
    }
}

impl<'c> Teach<'c> {
    /// The words `keep` keeps (see [`Views::narrow`] and [`Corpus::folds`]).
    pub fn only(&self, keep: impl Fn(&'c Lexeme) -> bool) -> Teach<'c> {
        Words {
            parts: (self.parts.iter())
                .map(|d| d.iter().copied().filter(|l| keep(l)).collect())
                .collect(),
            scope: PhantomData,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A language of one part of speech, with no hooks.
    pub(crate) fn plain() -> Language {
        struct Plain;
        impl crate::spec::Hooks for Plain {}
        Language {
            name: "plain",
            display: "Plain",
            wiktionary: "plain",
            version: "0.0.0",
            description: "",
            features: vec![],
            parts: vec![PartOfSpeech::default()],
            spelling: crate::spec::Spelling::default(),
            tags: crate::spec::TagPolicy::default(),
            hooks: Box::new(Plain),
            extra: None,
            readme_intro: "",
            nonce: vec![],
            editions: vec![],
        }
    }

    #[test]
    fn no_family_spans_two_views() {
        let lang = plain();
        // Each word `wN` lists the form-of page `pN`, which links to `qN`.
        let word = |key: String, of, forms: Vec<String>, links: Vec<String>| Lexeme {
            lemma: key.clone(),
            full: key.clone(),
            cells: vec![forms],
            key,
            inherent: vec![],
            order: 0,
            senses: 1,
            source: 0,
            vulgar: false,
            of,
            editors: Default::default(),
            links,
        };
        use crate::extract::Of::{Form, Own};
        // and the link-only page `jN` links `qN` and `xN`.
        let lexemes = (0..300)
            .flat_map(|i| {
                let (w, p, q, x) = (
                    format!("w{i}"),
                    format!("p{i}"),
                    format!("q{i}"),
                    format!("x{i}"),
                );
                // Every third `qN` is another edition's.
                let other = |mut l: Lexeme| {
                    l.source = u8::from(i % 3 == 0);
                    l
                };
                [
                    word(w.clone(), Own, vec![w, p.clone()], vec![]),
                    word(p.clone(), Form, vec![p], vec![q.clone()]),
                    other(word(q.clone(), Own, vec![q], vec![])),
                    word(x.clone(), Own, vec![x], vec![]),
                ]
            })
            .collect();
        let pages = (0..300)
            .map(|i| crate::extract::Page {
                key: format!("j{i}"),
                links: vec![format!("q{i}"), format!("x{i}")],
            })
            .collect();
        let data = vec![PosData {
            lexemes,
            pages,
            ..PosData::default()
        }];
        let corpus = Corpus::new(&lang, &data).unwrap();
        let ptrs = |w: &[&Lexeme]| -> HashSet<*const Lexeme> {
            w.iter().map(|l| std::ptr::from_ref(*l)).collect()
        };
        for test in 0..10 {
            let v = corpus.split(test).unwrap();
            // The next tenth, but the READMEs' when another is scored.
            let dev = if test == 9 { 1 } else { test + 1 };
            assert!(dev != test && (test == eval::TEST || dev != eval::TEST));
            // A group's tenth is its smallest key's, `jN`: never the
            // production family map's.
            let group = |l: &Lexeme| l.key.get(1..).unwrap_or_default().to_string();
            let tenth = |l: &Lexeme| eval::bucket(&format!("j{}", group(l)));
            let expect = |keep: &dyn Fn(&Lexeme) -> bool| -> HashSet<*const Lexeme> {
                (data[0].lexemes.iter())
                    .filter(|l| (test == eval::TEST || tenth(l) != eval::TEST) && keep(l))
                    .map(std::ptr::from_ref)
                    .collect()
            };
            assert_eq!(
                ptrs(v.train.own(0)),
                expect(&|l| ![test, dev].contains(&tenth(l)))
            );
            assert_eq!(ptrs(v.dev.own(0)), expect(&|l| tenth(l) == dev));
            assert_eq!(
                ptrs(v.test.own(0)),
                expect(&|l| tenth(l) == test && l.source == 0)
            );
            assert!((v.dev.own(0).iter()).any(|l| l.source == 1) && !v.test.own(0).is_empty());
            let families =
                |w: &[&Lexeme]| -> HashSet<String> { w.iter().map(|l| group(l)).collect() };
            let views = [
                families(v.train.own(0)),
                families(v.dev.own(0)),
                families(v.test.own(0)),
            ];
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                assert!(views[a].is_disjoint(&views[b]), "{test}: {a} {b}");
            }
        }
        assert!(corpus.split(10).is_err());
    }

    #[test]
    fn a_host_word_calibrates_where_its_key_has_no_word_in_any_edition() {
        // Turkish-like: adjectives learn from nouns. In the dev tenth, `kN`
        // is a noun of the main dump and an adjective of another edition
        // only: the noun is no adjective's dev word; `nN`, a noun alone, is.
        let mut lang = plain();
        let noun = PartOfSpeech {
            name: "noun",
            ..PartOfSpeech::default()
        };
        let adjective = PartOfSpeech {
            name: "adjective",
            learns_from: Some("noun"),
            ..PartOfSpeech::default()
        };
        lang.parts = vec![noun, adjective.clone()];
        let word = |key: &str, source| Lexeme {
            lemma: key.into(),
            full: key.into(),
            cells: vec![vec![key.into()]],
            key: key.into(),
            inherent: vec![],
            order: 0,
            senses: 1,
            source,
            vulgar: false,
            of: crate::extract::Of::Own,
            editors: Default::default(),
            links: vec![],
        };
        let keys: Vec<String> = (0..100).map(|i| format!("k{i}")).collect();
        let nouns = keys.iter().map(|k| word(k, 0));
        let lone: Vec<String> = (0..100).map(|i| format!("n{i}")).collect();
        let data = [
            PosData {
                lexemes: nouns.chain(lone.iter().map(|k| word(k, 0))).collect(),
                ..PosData::default()
            },
            PosData {
                lexemes: keys.iter().map(|k| word(k, 1)).collect(),
                ..PosData::default()
            },
        ];
        let corpus = Corpus::new(&lang, &data).unwrap();
        let v = corpus.split(eval::TEST).unwrap();
        let dev: Vec<&str> = (v.calibration(&lang, &adjective).iter())
            .map(|l| l.key.as_str())
            .collect();
        assert!(dev.iter().all(|k| k.starts_with('n')) && !dev.is_empty());
        assert!(keys.iter().any(|k| eval::bucket(k) == eval::DEV));
    }

    #[test]
    fn the_shipped_marks_are_every_word_s() {
        // When every word teaches (the shipped grammar), no word is left
        // out: the marks are every word's, as before families and views.
        let mut lang = plain();
        lang.spelling = crate::spec::Spelling {
            vowels: "aeiouā",
            fold: vec![('ā', 'a')],
            ..crate::spec::Spelling::default()
        };
        let letters: Vec<char> = "bcdfghklmnprst".chars().collect();
        // Two words a stem (`bbor`, `bbur`); every third stem's forms write
        // it long (`bbāras`), as the rules do; the roots write the others'
        // short (`bcara`). One lemma writes a mark (`māre`).
        let word = |i: usize| {
            let (n, s) = (letters.len(), i / 2);
            let stem = format!("{}{}", letters[s / n % n], letters[s % n]);
            let long = if s.is_multiple_of(3) { "ā" } else { "a" };
            let vowel = if i.is_multiple_of(2) { "o" } else { "u" };
            let key = format!("{stem}{vowel}r");
            let form = format!("{stem}{long}ras");
            Lexeme {
                lemma: key.clone(),
                full: key.clone(),
                cells: vec![vec![key.clone(), form]],
                key,
                inherent: vec![],
                order: 0,
                senses: 1,
                source: 0,
                vulgar: false,
                of: crate::extract::Of::Own,
                editors: Default::default(),
                links: vec![],
            }
        };
        let data = [PosData {
            lexemes: ((0..150).map(word))
                .chain([Lexeme {
                    full: "māre".into(),
                    ..word(150)
                }])
                .collect(),
            ..PosData::default()
        }];
        let corpus = Corpus::new(&lang, &data).unwrap();
        let all = corpus.all(eval::TEST);
        let every: Teach<'_> = Words {
            parts: vec![data[0].lexemes.iter().collect()],
            scope: PhantomData,
        };
        assert!(
            data[0]
                .lexemes
                .iter()
                .any(|l| corpus.tenth(l) == eval::TEST)
        );
        let same =
            |a: &[&Lexeme], b: &[&Lexeme]| a.iter().zip(b).all(|(x, y)| std::ptr::eq(*x, *y));
        assert!(all.own(0).len() == every.own(0).len() && same(all.own(0), every.own(0)));
        let script = crate::script::Script::new(&lang.spelling);
        let marks = |t: &Teach<'_>| {
            let m = crate::marks(&lang, &script.orthography(), t, Default::default());
            format!("{:?}", m.unwrap().unwrap())
        };
        let shipped = marks(&all);
        assert!(shipped.contains("(\"bcara\", 'a')"), "{shipped}");
        assert_eq!(shipped, marks(&every));
        // A fit's marks are its own inputs': a fit with no fold table first
        // leaves the next one's fresh, and so does narrowing.
        let views = corpus.split(eval::TEST).unwrap();
        let bare = crate::script::Script::new(&crate::spec::Spelling::default());
        let fit = |v: &Views<'_>, s: &crate::script::Script| {
            format!(
                "{:?}",
                v.fit(&lang, s.orthography(), Default::default())
                    .unwrap()
                    .marks
            )
        };
        assert_eq!(fit(&views, &bare), "None");
        assert_eq!(
            fit(&views, &script),
            format!("Some({})", marks(views.train()))
        );
        let none = views.narrow(|_| false);
        let fresh = crate::marks(
            &lang,
            &script.orthography(),
            none.train(),
            Default::default(),
        );
        assert_eq!(fit(&none, &script), format!("{:?}", fresh.unwrap()));
    }
}
