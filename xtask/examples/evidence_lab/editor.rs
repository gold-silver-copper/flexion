use std::collections::{BTreeMap, HashMap, hash_map::Entry};

use super::Backend;

pub struct Editor<'g, B: Backend<'g>> {
    grammar: &'g dyn flexion::Inflect,
    lemma: &'g str,
    pub(super) backend: B, // Allow the observer to inspect delivered occurrences.
    // None is a permanent tombstone; the map's length supplies insertion ordinals.
    ids: HashMap<u64, Option<usize>>,
    clues: BTreeMap<usize, (usize, String)>,
    resets: usize,
}

impl<'g, B: Backend<'g>> Editor<'g, B> {
    pub fn new(grammar: &'g dyn flexion::Inflect, lemma: &'g str) -> Self {
        Self {
            grammar,
            lemma,
            backend: B::new(grammar, lemma),
            ids: HashMap::new(),
            clues: BTreeMap::new(),
            resets: 0,
        }
    }

    pub fn insert(&mut self, id: u64, clue: Option<(usize, String)>) -> bool {
        let ordinal = self.ids.len();
        let Entry::Vacant(entry) = self.ids.entry(id) else {
            return false;
        };
        entry.insert(Some(ordinal));
        if let Some(clue) = clue {
            self.backend.append(Some(clue.clone()));
            self.clues.insert(ordinal, clue);
        }
        true
    }

    pub fn replace(&mut self, id: u64, clue: Option<(usize, String)>) -> bool {
        let Some(&Some(ordinal)) = self.ids.get(&id) else {
            return false;
        };
        if self.clues.get(&ordinal) == clue.as_ref() {
            return true;
        }
        match clue {
            Some(clue) => {
                let append = self
                    .clues
                    .last_key_value()
                    .is_none_or(|(&last, _)| last < ordinal);
                if append {
                    self.backend.append(Some(clue.clone()));
                }
                self.clues.insert(ordinal, clue);
                if !append {
                    self.rebuild();
                }
            }
            None => {
                self.clues.remove(&ordinal);
                self.rebuild();
            }
        }
        true
    }

    pub fn withdraw(&mut self, id: u64) -> bool {
        let Some(ordinal) = self.ids.get_mut(&id).and_then(Option::take) else {
            return false;
        };
        if self.clues.remove(&ordinal).is_some() {
            self.rebuild();
        }
        true
    }

    pub fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<flexion::Candidate<'g>>> {
        self.backend.ranked(targets)
    }

    pub fn top(&mut self, targets: &[usize]) -> Vec<Option<String>> {
        self.backend.top(targets)
    }

    pub fn retained(&self) -> (usize, usize) {
        self.backend.retained()
    }

    pub fn text_bytes(&self) -> usize {
        self.clues.values().map(|(_, text)| text.len()).sum()
    }

    pub fn resets(&self) -> usize {
        self.resets
    }

    fn rebuild(&mut self) {
        self.backend = B::new(self.grammar, self.lemma);
        self.resets += 1;
        for clue in self.clues.values() {
            self.backend.append(Some(clue.clone()));
        }
    }
}
