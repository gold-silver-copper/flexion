use flexion::{Candidate, Inflect, Known};

/// A lazy, whole-table snapshot of one word's current evidence revision.
pub struct Engine<'g> {
    grammar: &'g dyn Inflect,
    lemma: &'g str,
    journal: Vec<(usize, String)>,
    snapshot: Option<Vec<Vec<Candidate<'g>>>>,
}

impl<'g> Engine<'g> {
    pub fn new(grammar: &'g dyn Inflect, lemma: &'g str) -> Self {
        Self {
            grammar,
            lemma,
            journal: Vec::new(),
            snapshot: None,
        }
    }

    pub fn append(&mut self, clue: Option<(usize, String)>) {
        if let Some(clue) = clue {
            // Even a clue that leaves the table unchanged can matter after a
            // subsequent clue. The snapshot never substitutes for the journal.
            self.journal.push(clue);
            self.snapshot = None;
        }
    }

    pub fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<Candidate<'g>>> {
        self.project(targets, <[Candidate<'g>]>::to_vec)
    }

    pub fn top(&mut self, targets: &[usize]) -> Vec<Option<String>> {
        self.project(targets, |list| list.first().map(|c| c.form.clone()))
    }

    pub fn retained(&self) -> (usize, usize) {
        let Some(table) = &self.snapshot else {
            return (0, 0);
        };
        (table.len(), table.iter().map(|r| super::letters(r)).sum())
    }

    fn project<T>(
        &mut self,
        targets: &[usize],
        mut read: impl FnMut(&[Candidate<'g>]) -> T,
    ) -> Vec<T> {
        if targets.is_empty() {
            return Vec::new();
        }
        let table = self.snapshot.get_or_insert_with(|| {
            let forms: Vec<_> = self
                .journal
                .iter()
                .map(|(cell, form)| (*cell, form.as_str()))
                .collect();
            let known = Known {
                forms: &forms,
                ..Known::default()
            };
            self.grammar.table(self.lemma, &known)
        });
        targets
            .iter()
            .map(|&cell| read(table.get(cell).map_or(&[], Vec::as_slice)))
            .collect()
    }
}
