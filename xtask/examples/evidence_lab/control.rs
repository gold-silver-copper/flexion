use std::collections::{HashMap, HashSet};

use flexion::{Candidate, Inflect, Known};

enum Cached<'g> {
    Top(Option<String>),
    Ranked(Vec<Candidate<'g>>),
}

/// Project one citation's table as the caller supplies more evidence.
pub struct Engine<'g> {
    grammar: &'g dyn Inflect,
    lemma: &'g str,
    journal: Vec<(usize, String)>,
    cache: HashMap<usize, Cached<'g>>,
}

impl<'g> Engine<'g> {
    pub fn new(grammar: &'g dyn Inflect, lemma: &'g str) -> Self {
        Self {
            grammar,
            lemma,
            journal: Vec::new(),
            cache: HashMap::new(),
        }
    }

    pub fn append(&mut self, clue: Option<(usize, String)>) {
        if let Some(clue) = clue {
            // An apparently redundant clue can matter after a later conflict.
            self.journal.push(clue);
            self.cache.clear();
        }
    }

    pub fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<Candidate<'g>>> {
        let misses = self.misses(targets, |cached| matches!(cached, Some(Cached::Ranked(_))));
        if !misses.is_empty() {
            let forms = self.forms();
            let known = Known {
                forms: &forms,
                ..Known::default()
            };
            let answers = self.grammar.table_cells(self.lemma, &misses, &known);
            let values = answers.into_iter().map(Cached::Ranked);
            self.cache.extend(misses.into_iter().zip(values));
        }
        targets
            .iter()
            .map(|cell| match self.cache.get(cell) {
                Some(Cached::Ranked(candidates)) => candidates.clone(),
                _ => Vec::new(),
            })
            .collect()
    }

    pub fn top(&mut self, targets: &[usize]) -> Vec<Option<String>> {
        let misses = self.misses(targets, |cached| cached.is_some());
        if !misses.is_empty() {
            let forms = self.forms();
            let known = Known {
                forms: &forms,
                ..Known::default()
            };
            let answers = self.grammar.table_cells_top1(self.lemma, &misses, &known);
            let values = answers.into_iter().map(Cached::Top);
            self.cache.extend(misses.into_iter().zip(values));
        }
        targets
            .iter()
            .map(|cell| match self.cache.get(cell) {
                Some(Cached::Top(form)) => form.clone(),
                Some(Cached::Ranked(candidates)) => candidates.first().map(|c| c.form.clone()),
                None => None,
            })
            .collect()
    }

    fn misses(&self, targets: &[usize], hit: impl Fn(Option<&Cached<'g>>) -> bool) -> Vec<usize> {
        let cells = self.grammar.cells();
        let mut seen = HashSet::new();
        targets
            .iter()
            .copied()
            .filter(|&cell| cell < cells && !hit(self.cache.get(&cell)) && seen.insert(cell))
            .collect()
    }

    pub fn retained(&self) -> (usize, usize) {
        let bytes = self.cache.values().map(|entry| match entry {
            Cached::Top(form) => form.as_ref().map_or(0, String::len),
            Cached::Ranked(list) => super::letters(list),
        });
        (self.cache.len(), bytes.sum())
    }

    fn forms(&self) -> Vec<(usize, &str)> {
        self.journal
            .iter()
            .map(|(cell, form)| (*cell, form.as_str()))
            .collect()
    }
}
