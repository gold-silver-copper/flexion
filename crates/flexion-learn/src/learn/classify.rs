//! One classification pass. Phrase factoring may request another pass with
//! different words and cells, so never carry assignments across that boundary.
use super::{
    Analyzed, Evidence, Shape, Word, analyze, builds, first_form, infer, inherent,
    merge_partial_paradigms, paradigms, reduplicate, refer, referrals, rehome,
};
use crate::choose::{self, Settings};
use crate::genealogy::{self, Decision, Stage};
use flexion::{Choice, DERIVED, Orthography, Paradigm, Relation};

pub(super) struct Classification<'s> {
    pub(super) found: Option<(usize, Vec<Relation<'s>>)>,
    pub(super) analyses: Vec<Analyzed>,
    pub(super) feature_choice: Option<Choice<'s, u8>>,
    pub(super) evidence: Evidence,
    pub(super) laws: Vec<crate::laws::Law>,
    pub(super) program: Option<sound_law::Program<'static>>,
    pub(super) paradigms: Vec<Paradigm<'s>>,
    pub(super) assignment: Vec<u16>,
    pub(super) classes: Vec<(char, Vec<char>)>,
}

pub(super) fn classify<'s>(
    orthography: &Orthography<'_>,
    words: &[Word],
    shape: &Shape,
    settings: Settings,
    seed_harmony: &[crate::laws::Law],
    trace: &mut crate::trace::Trace,
) -> Classification<'s> {
    let found = referrals(words, shape);
    let mut analyses: Vec<Analyzed> = words.iter().map(analyze).collect();
    reduplicate(&mut analyses, shape.cells);
    let mut feature_examples: Vec<(String, u8)> = Vec::new();
    if let Some((f, referrals)) = &found {
        for (w, a) in words.iter().zip(analyses.iter_mut()) {
            let value = w.inherent.get(*f).copied().filter(|&v| v != u8::MAX);
            let value = value.or_else(|| infer(w, referrals));
            // Learned from the words whose forms it decides: those whose
            // cells it chooses between differ.
            let decides = referrals.iter().any(|r| {
                let forms: Option<Vec<&str>> = r
                    .from
                    .iter()
                    .map(|&c| first_form(w, usize::from(c)))
                    .collect();
                forms.is_some_and(|f| f.windows(2).any(|p| p.first() != p.get(1)))
            });
            if let Some(v) = value {
                if decides {
                    feature_examples.push((w.key.clone(), v));
                }
                refer(w, a, referrals, v);
            }
        }
    }
    let feature_choice = found
        .as_ref()
        .map(|_| choose::learn(&feature_examples, settings, |_, _| true));
    trace.mark("analyses");
    let (paradigms, assignment) = paradigms(words, &analyses, shape);
    trace.mark("paradigms");
    genealogy::record(Stage::InitialClasses, || Decision::Classes {
        words: words.len(),
        paradigms: paradigms.len(),
    });
    // Paradigms that differ only by a change where stem meets ending are
    // one paradigm and a sound law.
    let law_words: Vec<crate::laws::Word<'_>> = words
        .iter()
        .zip(&analyses)
        .map(|(w, a)| crate::laws::Word {
            letters: &w.letters,
            forms: a
                .cells
                .iter()
                .take(shape.cells)
                .enumerate()
                .map(|(c, p)| first_form(w, c).filter(|_| p.as_deref() != Some(DERIVED)))
                .collect(),
        })
        .collect();
    let (laws, program, paradigms, assignment) = crate::laws::learn_with_harmony(
        orthography,
        &law_words,
        paradigms,
        assignment,
        trace,
        seed_harmony,
    );
    genealogy::record(Stage::Laws, || Decision::Classes {
        words: words.len(),
        paradigms: paradigms.len(),
    });
    for law in &laws {
        genealogy::record(Stage::Laws, || Decision::Law { law: law.clone() });
    }
    let (mut paradigms, assignment) = rehome(
        orthography,
        &law_words,
        paradigms,
        assignment,
        program.as_ref(),
    );
    inherent(words, &assignment, &mut paradigms);
    let (paradigms, assignment) = merge_partial_paradigms(
        orthography,
        &law_words,
        &analyses,
        shape,
        program.as_ref(),
        paradigms,
        assignment,
    );
    trace.mark("rehome and inherent");
    genealogy::record(Stage::Rehome, || Decision::Classes {
        words: words.len(),
        paradigms: paradigms.len(),
    });
    // A word several paradigms fit votes by what the words ending as it
    // does have (see [`Evidence::vote`]).
    let evidence = Evidence::new(words, &assignment);
    let (mut paradigms, assignment) = {
        let now: Vec<((&Word, &crate::laws::Word<'_>), u16)> = words
            .iter()
            .zip(&law_words)
            .zip(assignment.iter().copied())
            .collect();
        let voted = crate::par::map(&now, |&((w, forms), p)| {
            let has = forms.forms.iter().flatten().count();
            evidence.vote(w, p, |id| {
                has > 0
                    && paradigms.get(usize::from(id)).is_some_and(|par| {
                        builds(orthography, &paradigms, program.as_ref(), par, forms) == has
                    })
            })
        });
        crate::laws::drop_empty(paradigms, voted)
    };
    inherent(words, &assignment, &mut paradigms);
    genealogy::record(Stage::Reassignment, || Decision::Classes {
        words: words.len(),
        paradigms: paradigms.len(),
    });
    let classes: Vec<(char, Vec<char>)> = laws
        .iter()
        .filter_map(|l| match &l.change {
            crate::laws::Change::Harmony { map, .. } => Some(map),
            _ => None,
        })
        .flatten()
        .fold(Vec::new(), |mut classes, &(class, _, value)| {
            match classes.iter_mut().find(|(c, _)| *c == class) {
                Some((_, values)) if !values.contains(&value) => values.push(value),
                Some(_) => {}
                None => classes.push((class, vec![value])),
            }
            classes
        });
    Classification {
        found,
        analyses,
        feature_choice,
        evidence,
        laws,
        program,
        paradigms,
        assignment,
        classes,
    }
}
