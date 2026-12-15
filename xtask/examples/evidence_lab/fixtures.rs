//! Invented grammars, including the two projection counterexamples in flexion.
use flexion::{Choice, Grammar, Orthography, Paradigm, Relation, Side};
use std::borrow::Cow;

pub type Model = Grammar<'static, u8>;

fn model(width: usize, lemma: &'static str, table: String) -> Model {
    let paradigm = Paradigm {
        name: "invented".into(),
        words: 1,
        lemma: lemma.into(),
        parent: None,
        reads: None,
        affix: None,
        stems: "".into(),
        inherent: Cow::Borrowed(&[]),
        table: table.into(),
    };
    Grammar {
        orthography: Orthography {
            case: Some(&[]),
            ..Orthography::default()
        },
        cells: width,
        lemma_cell: Some(0),
        capitalized: false,
        paradigms: vec![paradigm].into(),
        paradigm: Choice {
            side: Side::End,
            rules: Cow::Borrowed(&[]),
            exceptions: Cow::Borrowed(&[]),
            cues: Cow::Borrowed(&[]),
        },
        relations: Cow::Borrowed(&[]),
        feature: None,
        prefixes: None,
        heads: Default::default(),
        compound: None,
        kept: Cow::Borrowed(&[]),
        accent: None,
        laws: None,
        spellings: Cow::Borrowed(&[]),
        marks: None,
        slots: Cow::Borrowed(&[]),
        tables: Cow::Borrowed(&[]),
        irregular: Default::default(),
        smoothing: 1.0,
        sharpness: flexion::Sharpness::ONE,
        trust: flexion::Trust::FULL,
    }
}

pub fn listed(width: usize) -> Model {
    const PERFECT: u16 = 1;
    const SECOND: u16 = 2;
    let extra = "\t~x|~y".repeat(width.saturating_sub(3));
    let mut g = model(width, "~ō", format!("~ō\t~āvī\t={extra}"));
    g.paradigm.exceptions = Cow::Borrowed(&[(Cow::Borrowed("#ferō"), 0)]);
    let edge = flexion::relation!(SECOND, [PERFECT], [("~ī", "~istī")], rules {
        "" => [0 10],
    } listed {}, true, None);
    g.relations = vec![edge].into();
    g
}

pub fn ambiguous() -> Model {
    let mut g = model(3, "~", "~\t~i\t~o|~u".into());
    let mut other = model(3, "~", "~\t~a\t~e".into());
    g.paradigms.to_mut().append(other.paradigms.to_mut());
    g.paradigm = flexion::choice! {
        rules { "" => [0 4, 1 6] }
        listed {}
    };
    g
}

pub fn dominant() -> Model {
    let mut g = ambiguous();
    g.paradigm = flexion::choice! {
        rules { "" => [0 90, 1 10] regular }
        listed {}
    };
    g
}

pub fn cycle() -> Model {
    let mut g = model(3, "~", "=\t=\t=\t~s|~es".into());
    let relation = |cell, from| Relation {
        cell,
        from: Cow::Borrowed(from),
        changes: Cow::Borrowed(&[]),
        change: None,
        listed: false,
        analogy: None,
    };
    let edges = vec![relation(0, &[1, 3]), relation(1, &[0]), relation(2, &[3])];
    g.relations = edges.into();
    g.feature = Some((0, g.paradigm.clone()));
    g
}
