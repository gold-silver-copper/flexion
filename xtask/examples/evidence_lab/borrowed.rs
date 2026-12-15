use flexion::{Candidate, Inflect, Known};
use std::collections::HashSet;

struct Occurrence {
    id: u64,
    clue: Option<(usize, String)>,
}

pub struct Editor<'g> {
    grammar: &'g dyn Inflect,
    lemma: &'g str,
    used_ids: HashSet<u64>,
    live: Vec<Occurrence>,
}

impl<'g> Editor<'g> {
    pub fn new(grammar: &'g dyn Inflect, lemma: &'g str) -> Self {
        Self {
            grammar,
            lemma,
            used_ids: HashSet::new(),
            live: Vec::new(),
        }
    }

    pub fn insert(&mut self, id: u64, clue: Option<(usize, String)>) -> bool {
        if !self.used_ids.insert(id) {
            return false;
        }
        self.live.push(Occurrence { id, clue });
        true
    }

    pub fn replace(&mut self, id: u64, clue: Option<(usize, String)>) -> bool {
        let Some(occurrence) = self.live.iter_mut().find(|occurrence| occurrence.id == id) else {
            return false;
        };
        occurrence.clue = clue;
        true
    }

    pub fn withdraw(&mut self, id: u64) -> bool {
        let before = self.live.len();
        self.live.retain(|occurrence| occurrence.id != id);
        self.live.len() != before
    }

    pub fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<Candidate<'g>>> {
        self.grammar.table_cells(
            self.lemma,
            targets,
            &Known {
                forms: &self.forms(),
                ..Known::default()
            },
        )
    }

    pub fn top(&mut self, targets: &[usize]) -> Vec<Option<String>> {
        self.grammar.table_cells_top1(
            self.lemma,
            targets,
            &Known {
                forms: &self.forms(),
                ..Known::default()
            },
        )
    }

    pub fn forms(&self) -> Vec<(usize, &str)> {
        self.answered().collect()
    }

    pub fn text_bytes(&self) -> usize {
        self.answered().map(|(_, text)| text.len()).sum()
    }

    fn answered(&self) -> impl Iterator<Item = (usize, &str)> {
        self.live
            .iter()
            .filter_map(|occurrence| occurrence.clue.as_ref())
            .map(|(cell, text)| (*cell, text.as_str()))
    }
}
