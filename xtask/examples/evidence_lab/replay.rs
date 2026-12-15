use flexion::{Candidate, Inflect, Known};

/// Direct public caller: keep exactly what a future projection might need.
pub struct Engine<'g> {
    grammar: &'g dyn Inflect,
    lemma: &'g str,
    journal: Vec<(usize, String)>,
}

impl<'g> Engine<'g> {
    pub fn new(grammar: &'g dyn Inflect, lemma: &'g str) -> Self {
        Self {
            grammar,
            lemma,
            journal: Vec::new(),
        }
    }

    pub fn append(&mut self, clue: Option<(usize, String)>) {
        self.journal.extend(clue);
    }

    pub fn retained(&self) -> (usize, usize) {
        (0, 0)
    }

    fn forms(&self) -> Vec<(usize, &str)> {
        self.journal.iter().map(|(i, s)| (*i, s.as_str())).collect()
    }

    pub fn ranked(&mut self, targets: &[usize]) -> Vec<Vec<Candidate<'g>>> {
        let forms = self.forms();
        let known = Known {
            forms: &forms,
            ..Known::default()
        };
        self.grammar.table_cells(self.lemma, targets, &known)
    }

    pub fn top(&mut self, targets: &[usize]) -> Vec<Option<String>> {
        let forms = self.forms();
        let known = Known {
            forms: &forms,
            ..Known::default()
        };
        self.grammar.table_cells_top1(self.lemma, targets, &known)
    }
}
