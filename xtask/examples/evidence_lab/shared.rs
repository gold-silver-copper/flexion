//! Synthesis: one owner for evidence, one sparse ranked result per demanded cell.
use super::{borrowed, letters};
use flexion::{Candidate, Inflect};
use std::collections::{BTreeMap, BTreeSet};

pub struct Editor<'g> {
    source: borrowed::Editor<'g>,
    cells: usize,
    answers: BTreeMap<usize, Vec<Candidate<'g>>>,
}

impl<'g> Editor<'g> {
    pub fn new(grammar: &'g dyn Inflect, lemma: &'g str) -> Self {
        Self {
            source: borrowed::Editor::new(grammar, lemma),
            cells: grammar.cells(),
            answers: BTreeMap::new(),
        }
    }

    pub fn insert(&mut self, id: u64, clue: Option<(usize, String)>) -> bool {
        let answered = clue.is_some();
        let ok = self.source.insert(id, clue);
        if ok && answered {
            self.answers.clear();
        }
        ok
    }

    pub fn replace(&mut self, id: u64, clue: Option<(usize, String)>) -> bool {
        let ok = self.source.replace(id, clue);
        if ok {
            self.answers.clear();
        }
        ok
    }

    pub fn withdraw(&mut self, id: u64) -> bool {
        let ok = self.source.withdraw(id);
        if ok {
            self.answers.clear();
        }
        ok
    }

    fn fill(&mut self, targets: &[usize]) {
        let needed: BTreeSet<_> = targets
            .iter()
            .copied()
            .filter(|&i| i < self.cells && !self.answers.contains_key(&i))
            .collect();
        if !needed.is_empty() {
            let cells: Vec<_> = needed.into_iter().collect();
            let lists = self.source.ranked(&cells);
            self.answers.extend(cells.into_iter().zip(lists));
        }
    }

    pub fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<Candidate<'g>>> {
        self.fill(targets);
        targets
            .iter()
            .map(|i| self.answers.get(i).cloned().unwrap_or_default())
            .collect()
    }

    pub fn top(&mut self, targets: &[usize]) -> Vec<Option<String>> {
        self.fill(targets);
        targets
            .iter()
            .map(|i| Some(self.answers.get(i)?.first()?.form.clone()))
            .collect()
    }

    pub fn retained(&self) -> (usize, usize) {
        let bytes = self.answers.values().map(|r| letters(r)).sum();
        (self.answers.len(), bytes)
    }

    pub fn forms(&self) -> Vec<(usize, &str)> {
        self.source.forms()
    }

    pub fn text_bytes(&self) -> usize {
        self.source.text_bytes()
    }
}
