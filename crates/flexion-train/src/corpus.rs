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

/// A small part's fold: the words it learns from, and those it asks.
pub type Fold<'c> = (Teach<'c>, Vec<usize>);

/// What a run scoring one tenth sees.
pub struct Views<'c> {
    pub train: Teach<'c>,
    pub dev: Held<'c>,
    pub test: Held<'c>,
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

    /// The `i`th part's own words a run scoring `test` may see, for showing
    /// and counting (`inspect`, `bench`): no learner takes a [`Shown`].
    pub fn shown(&self, i: usize, test: u64) -> impl Iterator<Item = Shown<'d>> {
        (self.data.get(i).into_iter().flat_map(|d| &d.lexemes))
            .filter(move |l| self.visible(test, l))
            .map(|l| Shown {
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
    pub fn folds<'c>(&'c self, every: &Teach<'c>, own: &[&'c Lexeme]) -> (Vec<Fold<'c>>, bool) {
        let families: HashSet<&str> = own.iter().map(|l| self.family(l)).collect();
        let by_tenth = families.len() > 10;
        let fold = |l: &'c Lexeme| {
            (
                by_tenth.then(|| self.tenth(l)),
                (!by_tenth).then(|| self.family(l)),
            )
        };
        let mut folds: std::collections::BTreeMap<_, Vec<usize>> = Default::default();
        for (i, l) in own.iter().enumerate() {
            folds.entry(fold(l)).or_default().push(i);
        }
        let folds = (folds.into_iter())
            .map(|(f, asked)| (every.only(|l| fold(l) != f), asked))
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

    /// Every word a run scoring `test` may see: what the shipped grammar
    /// (`test` [`eval::TEST`]) and a small part's folds learn from.
    pub fn all(&self, test: u64) -> Teach<'d> {
        self.pick(|l| self.visible(test, l))
    }

    /// The views of a run scoring tenth `test`.
    pub fn split(&self, test: u64) -> Views<'d> {
        let dev = dev_of(test);
        let main = |l: &Lexeme, t| self.tenth(l) == t && l.source == 0;
        Views {
            train: self.pick(|l| ![test, dev].contains(&self.tenth(l)) && self.visible(test, l)),
            dev: self.pick(|l| main(l, dev)),
            test: self.pick(|l| main(l, test)),
        }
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
    /// The words `keep` keeps (`try --train-share`, `--without-editions`,
    /// a small part's asked families left out).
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
                [
                    word(w.clone(), Own, vec![w, p.clone()], vec![]),
                    word(p.clone(), Form, vec![p], vec![q.clone()]),
                    word(q.clone(), Own, vec![q], vec![]),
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
        for test in [eval::TEST, eval::DEVELOP] {
            let v = corpus.split(test);
            let families = |w: &[&Lexeme]| -> HashSet<String> {
                w.iter().map(|l| corpus.family(l).to_string()).collect()
            };
            let views = [
                families(v.train.own(0)),
                families(v.dev.own(0)),
                families(v.test.own(0)),
            ];
            assert!(views.iter().all(|f| !f.is_empty()));
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                assert!(views[a].is_disjoint(&views[b]), "{test}: {a} {b}");
            }
            let words: usize = views.iter().map(HashSet::len).sum();
            // Every family in one view, but the READMEs' tenth when developing.
            assert_eq!(words == 300, test == eval::TEST, "{test}");
        }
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
        let word = |i: usize, long: bool| {
            let n = letters.len();
            let stem = format!("{}{}", letters[i / n % n], letters[i % n]);
            let key = format!("{stem}ar");
            let form = format!("{stem}{}ras", if long { "ā" } else { "a" });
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
            lexemes: (0..150).map(|i| word(i, i % 3 == 0)).collect(),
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
            format!("{:?}", m.unwrap())
        };
        assert_eq!(marks(&all), marks(&every));
    }
}
