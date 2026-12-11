//! Fold-fitted NFD carrier edits and independent mark restoration.

use super::{
    Bundle, Row,
    codec::Codec,
    nfc,
    transducer::{Op, align_ops, fit_has_marks, mix},
};
use flexion_learn::eval::hash;
use std::collections::{BTreeMap, HashMap};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Unit {
    base: Option<char>,
    marks: String,
}

fn encode(text: &str) -> Vec<Unit> {
    let mut units: Vec<Unit> = Vec::new();
    for ch in text.nfd() {
        if is_combining_mark(ch) {
            if let Some(last) = units.last_mut() {
                last.marks.push(ch);
            } else {
                units.push(Unit {
                    base: None,
                    marks: ch.to_string(),
                });
            }
        } else {
            units.push(Unit {
                base: Some(ch),
                marks: String::new(),
            });
        }
    }
    units
}

fn decode(units: &[Unit]) -> String {
    let mut text = String::new();
    for u in units {
        text.extend(u.base);
        text.push_str(&u.marks);
    }
    nfc(&text)
}

// The leading-mark unit uses a temporary stand-in only in alignment. Select an
// unused scalar so even a literal NUL in the input cannot alias that unit.
fn align(source: &[Unit], output: &[Unit]) -> Option<Vec<Op>> {
    let mut leading = '\0';
    if source.iter().chain(output).any(|u| u.base.is_none()) {
        leading = (0..=0x10ffff)
            .filter_map(char::from_u32)
            .find(|&c| !source.iter().chain(output).any(|u| u.base == Some(c)))?;
    }
    let bases = |units: &[Unit]| {
        units
            .iter()
            .map(|u| u.base.unwrap_or(leading))
            .collect::<Vec<_>>()
    };
    align_ops(&bases(source), &bases(output), None, false)
}

struct Context<'a> {
    units: &'a [Unit],
    profile: u64,
}

impl<'a> Context<'a> {
    fn new(units: &'a [Unit]) -> Self {
        let profile = units.iter().fold(0, |p, u| mix(p, hash(&u.marks)));
        Self { units, profile }
    }

    fn base(&self, i: Option<usize>) -> u64 {
        i.and_then(|i| self.units.get(i))
            .map_or(1, |u| u.base.map_or(2, |c| u64::from(c) + 3))
    }

    fn marks(&self, i: Option<usize>) -> u64 {
        i.and_then(|i| self.units.get(i))
            .map_or(0, |u| hash(&u.marks))
    }

    fn position(&self, i: usize) -> u64 {
        mix(i as u64, self.units.len().saturating_sub(i) as u64)
    }

    fn left(&self, i: usize) -> u64 {
        mix(self.base(i.checked_sub(2)), self.base(i.checked_sub(1)))
    }

    fn right(&self, i: usize) -> u64 {
        mix(self.base(i.checked_add(1)), self.base(i.checked_add(2)))
    }

    fn edges(&self) -> (u64, u64) {
        let n = self.units.len();
        (
            mix(self.base(Some(0)), self.base(Some(1))),
            mix(self.base(n.checked_sub(2)), self.base(n.checked_sub(1))),
        )
    }
}

fn keys<const N: usize>(bundle: &Bundle, contexts: [u64; N]) -> [u64; N] {
    let b = hash(&bundle.canonical);
    let mut i = 0;
    contexts.map(|c| {
        i += 1;
        mix(b, mix(i, c))
    })
}

fn mark_keys(
    b: &Bundle,
    s: &Context<'_>,
    i: usize,
    t: &Context<'_>,
    j: usize,
    op: Op,
) -> [u64; 11] {
    let aligned = !matches!(op, Op::Ins(_));
    let old = s.marks(aligned.then_some(i));
    let neighbors = mix(
        s.marks(i.checked_sub(1)),
        s.marks(i.checked_add(usize::from(aligned))),
    );
    let new = t.base(Some(j));
    let pos = t.position(j);
    let (prefix, suffix) = s.edges();
    let tlocal = mix(t.left(j), mix(new, t.right(j)));
    let local = mix(s.left(i), mix(s.base(Some(i)), s.right(i)));
    let edge = mix(
        j.min(5) as u64,
        t.units.len().saturating_sub(j).min(5) as u64,
    );
    let action = if aligned {
        u64::from(matches!(op, Op::Sub(_))) + 1
    } else {
        0
    };
    let cue = mix(action, old);
    keys(
        b,
        [
            mix(pos, mix(tlocal, mix(local, cue))),
            mix(pos, mix(tlocal, mix(cue, neighbors))),
            mix(pos, mix(suffix, mix(new, cue))),
            mix(pos, mix(prefix, mix(new, cue))),
            mix(pos, mix(s.profile, mix(new, cue))),
            mix(pos, mix(s.profile, cue)),
            mix(pos, mix(new, mix(cue, neighbors))),
            mix(pos, mix(new, cue)),
            mix(pos, mix(cue, neighbors)),
            mix(pos, cue),
            mix(edge, mix(new, cue)),
        ],
    )
}

struct Votes<T>(HashMap<u64, (u32, BTreeMap<T, u32>)>);

impl<T: Clone + Ord> Votes<T> {
    fn new() -> Self {
        Self(HashMap::new())
    }

    fn add(&mut self, keys: &[u64], label: T) {
        for &key in keys {
            let (total, counts) = self.0.entry(key).or_default();
            *total = total.saturating_add(1);
            let count = counts.entry(label.clone()).or_default();
            *count = count.saturating_add(1);
        }
    }

    fn predict(&self, keys: &[u64], percent: u64) -> Option<&T> {
        keys.iter().find_map(|key| {
            let (total, counts) = self.0.get(key)?;
            let (label, votes) = counts.iter().max_by_key(|(_, count)| *count)?;
            (*votes >= 3 && u64::from(*votes) * 100 >= u64::from(*total) * percent).then_some(label)
        })
    }
}

#[derive(Clone, Ord, PartialOrd, Eq, PartialEq)]
enum MarkEdit {
    Keep,
    Set(String),
}

pub(super) struct Carrier {
    marks: Votes<MarkEdit>,
}

impl Carrier {
    // Both admission and inventories use fit rows only. Leave script codecs alone.
    pub(super) fn fit(codec: Codec, fit: &[&Row]) -> Option<Self> {
        if !fit_has_marks(codec, fit) {
            return None;
        }
        let mut model = Self {
            marks: Votes::new(),
        };
        for row in fit.iter().filter(|r| !r.unencodable) {
            model.observe(row);
        }
        Some(model)
    }

    fn observe(&mut self, row: &Row) {
        let source = encode(&row.lemma);
        let target = encode(&row.form);
        let Some(ops) = align(&source, &target) else {
            return;
        };
        let (s, t) = (Context::new(&source), Context::new(&target));
        let (mut i, mut j) = (0, 0);
        for op in ops {
            let input = source.get(i);
            let output = target.get(j);
            if !matches!(op, Op::Del | Op::End)
                && let Some(out) = output
            {
                let label =
                    if !matches!(op, Op::Ins(_)) && input.is_some_and(|u| u.marks == out.marks) {
                        MarkEdit::Keep
                    } else {
                        MarkEdit::Set(out.marks.clone())
                    };
                self.marks
                    .add(&mark_keys(&row.bundle, &s, i, &t, j, op), label);
                j += 1;
            }
            if !matches!(op, Op::Ins(_)) {
                i += 1;
            }
        }
    }

    pub(super) fn repair(&self, b: &Bundle, lemma: &str, incumbent: &str) -> Option<String> {
        self.restore(b, &encode(lemma), &encode(incumbent), 85)
    }

    fn restore(
        &self,
        b: &Bundle,
        source: &[Unit],
        target: &[Unit],
        percent: u64,
    ) -> Option<String> {
        let ops = align(source, target)?;
        let (s, t) = (Context::new(source), Context::new(target));
        let (mut i, mut j) = (0, 0);
        let mut output = Vec::with_capacity(target.len());
        for op in ops {
            if matches!(op, Op::End) {
                break;
            }
            if !matches!(op, Op::Del) {
                let mut u = target.get(j)?.clone();
                if let Some(edit) = self.marks.predict(&mark_keys(b, &s, i, &t, j, op), percent) {
                    match edit {
                        MarkEdit::Keep => {
                            if let Some(old) = source.get(i).filter(|_| !matches!(op, Op::Ins(_))) {
                                u.marks.clone_from(&old.marks);
                            }
                        }
                        MarkEdit::Set(marks) => u.marks.clone_from(marks),
                    }
                }
                output.push(u);
                j += 1;
            }
            if !matches!(op, Op::Ins(_)) {
                i += 1;
            }
        }
        let text = decode(&output);
        (!text.is_empty()).then_some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{bundle, fold_of, partition_fold};
    use super::*;

    #[test]
    fn carrier_roundtrip_is_nfc_for_scalars_and_mixed_sequences() {
        for ch in (0..=0x10ffff).filter_map(char::from_u32) {
            let mut buf = [0; 4];
            let s = ch.encode_utf8(&mut buf);
            assert_eq!(decode(&encode(s)), nfc(s));
        }
        for s in [
            "",
            "\u{301}\u{327}\0a\u{301}\u{327}",
            "a\u{34f}\u{301}☀\u{fe0f}",
            "각",
        ] {
            assert_eq!(decode(&encode(s)), nfc(s));
        }
    }

    fn row(lemma: &str, form: &str) -> Row {
        Row {
            lemma: lemma.into(),
            form: form.into(),
            bundle: bundle("V;PL").expect("bundle"),
            raw: "V;PL".into(),
            unencodable: false,
        }
    }

    #[test]
    fn factors_transfer_marks_across_unseen_carriers() {
        let rows = [
            row("ba", "báx"),
            row("ka", "káx"),
            row("ta", "táx"),
            row("ma", "máx"),
        ];
        let fit: Vec<_> = rows.iter().collect();
        let m = Carrier::fit(Codec::Identity, &fit).expect("marked fit");
        let b = &rows[0].bundle;
        assert_eq!(m.repair(b, "za", "zax").as_deref(), Some("záx"));
    }

    #[test]
    fn held_marks_cannot_activate_or_change_fold_fit() {
        let orth = flexion::Orthography::default();
        let fold = fold_of(orth, "held", 1);
        let mut rows: Vec<_> = ["cat", "bat", "rat", "hat", "mat", "pat", "fat"]
            .into_iter()
            .filter(|l| fold_of(orth, l, 1) != fold)
            .map(|l| row(l, l))
            .collect();
        assert!(!rows.is_empty());
        rows.push(row("held", "héld"));
        let refs: Vec<_> = rows.iter().collect();
        let (held, fit) = partition_fold(orth, &refs, fold, 1);
        assert_eq!(held.len(), 1);
        assert!(Carrier::fit(Codec::Identity, &fit).is_none());
        assert!(Carrier::fit(Codec::Identity, &refs).is_some());
        assert!(Carrier::fit(Codec::Devanagari, &refs).is_none());
    }
}
