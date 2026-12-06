//! Sparse multi-word cells as fixed/harmonic frames around pooled head words.
//!
//! Analytic cells (`eivät olisi ~`, `~ olacak mıyız`, `no ~`) are stripped to a
//! variable head, pooled into an existing 1-word cell or appended internal head
//! cell before learning, and emitted as one-change [`Relation`]s.

use crate::learn::{Shape, Word};
use crate::relations::Classes;
use flexion::{Casing, Choice, Orthography, Relation, Rule, Side, Written, pattern};
use sound_law::Program;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// Fewest lemmas to prove a frame directly (`n == 1` matches sibling frames).
const MIN_OBS: usize = 2;
/// Max share of 1-word lemmas attesting a cell (sparse SIGMORPHON 1–54% vs
/// dense Wiktionary 68–100%, which lose harmony/minority paradigms if cleared).
const MAX_FILL: f64 = 0.60;
/// Min share matching the modal frame (rejects Russian ~40% analytic future).
const FRAME_SHARE: f64 = 0.80;
/// Min share of shared lemmas with equal stripped heads to pool two cells.
const SAME_SHARE: f64 = 0.95;

type Heads = BTreeMap<usize, Written>;

/// Leading literal words (`before`) or trailing `(vowel_skeleton, modal_surface)`.
enum Frame {
    Before(String),
    After(String, String),
}

/// `(head, trailing_words)` observed for one lemma of a factored cell.
struct TailPair(String, String);

/// A factored multi-word cell ready to emit a one-change [`Relation`].
pub(crate) struct PhraseFrame {
    pub(crate) cell: usize,
    pub(crate) head: usize,
    frame: Frame,
    pairs: Vec<TailPair>,
}

/// Cells whose stripped heads agree; at most one existing 1-word cell each.
struct Cluster {
    existing: Option<usize>,
    frames: Vec<PhraseFrame>,
    heads: Heads,
    min: usize,
}

/// Lexicographic merge priority: `(shared, has_existing, equal, -lo, -hi)`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct MergeRank(usize, bool, usize, Reverse<usize>, Reverse<usize>);

/// Factor sparse word-framed multi-word cells in `words`, pooling heads into
/// existing 1-word cells or appended internal head cells in `sh`.
pub(crate) fn factor(o: &Orthography<'_>, words: &mut [Word], sh: &mut Shape) -> Vec<PhraseFrame> {
    let single = words.iter().filter(|w| !w.letters.contains(' ')).count();
    if sh.cells == 0 || single < MIN_OBS {
        return Vec::new();
    }
    let (mut clusters, mut singles, mut any_mw) = (Vec::new(), Vec::new(), false);
    for c in 0..sh.cells {
        let (mut obs, mut one_w) = (Vec::new(), Heads::new());
        for (wi, w) in words.iter().enumerate() {
            if !w.letters.contains(' ')
                && let Some(f) = w.cells.get(c).and_then(|fs| fs.first())
            {
                if !f.letters.contains(' ') {
                    one_w.insert(wi, plain(&f.letters, f.casing));
                }
                obs.push((wi, f));
            }
        }
        let stressed = !o.stress_marks.is_empty() && obs.iter().any(|(_, f)| f.stress.is_some());
        if sh.lemma_cell != Some(c) && !stressed {
            if let Some(cl) = detect(o, c, &obs, single) {
                any_mw = true;
                clusters.push(cl);
                continue;
            }
            if let &[(wi, f)] = obs.as_slice()
                && f.letters.contains(' ')
            {
                singles.push((c, wi, f));
            }
        }
        if !obs.is_empty() && share(one_w.len(), obs.len()) >= SAME_SHARE {
            clusters.push(Cluster {
                existing: Some(c),
                frames: vec![],
                heads: one_w,
                min: c,
            });
        }
    }
    if !any_mw {
        return Vec::new();
    }
    // Second pass: match `n == 1` cells against frames proved by sibling cells.
    let (mut pre, mut suf) = (BTreeSet::new(), BTreeSet::new());
    for f in clusters.iter().flat_map(|cl| &cl.frames) {
        match &f.frame {
            Frame::Before(b) => pre.insert(b.as_str()),
            Frame::After(sk, _) => suf.insert(sk.as_str()),
        };
    }
    let mut matched = Vec::new();
    for (c, wi, f) in singles {
        let Some(ch) = words.get(wi).and_then(|w| w.letters.chars().next()) else {
            continue;
        };
        let (s, ok) = (f.letters.as_str(), |h: &str| h.starts_with(ch));
        let (h, frame, a) = match (s.rsplit_once(' '), s.split_once(' ')) {
            (Some((p, h)), _) if ok(h) && pre.contains(p) => (h, Frame::Before(p.into()), ""),
            (_, Some((h, t))) if ok(h) && suf.contains(skel(o, t).as_str()) => {
                (h, Frame::After(skel(o, t), t.into()), t)
            }
            _ => continue,
        };
        let pairs = vec![TailPair(h.into(), a.into())];
        let heads = Heads::from([(wi, plain(h, f.casing))]);
        matched.push(mw_cluster(c, frame, pairs, heads));
    }
    clusters.extend(matched);
    clusters.sort_by_key(|cl| cl.min);
    merge_clusters(&mut clusters, sh.lemma_cell);

    let base_dims = sh.coordinates.iter().map(Vec::len).max().unwrap_or(0);
    let (mut internal, mut out) = (0usize, Vec::new());
    for cl in clusters.into_iter().filter(|c| !c.frames.is_empty()) {
        let head = cl.existing.unwrap_or_else(|| {
            let h = sh.cells;
            let id = u16::try_from(internal).unwrap_or(u16::MAX);
            // Duplicated id keeps dummies >= 2 dims apart; lone cells keep their coords.
            let mut coords = vec![u16::MAX; base_dims];
            coords.extend([id, id]);
            if let [only] = cl.frames.as_slice()
                && let Some(s) = sh.coordinates.get_mut(only.cell)
            {
                std::mem::swap(s, &mut coords);
            }
            sh.cells += 1;
            sh.names.push(format!("head_{internal}"));
            sh.coordinates.push(coords);
            words.iter_mut().for_each(|w| w.cells.push(Vec::new()));
            internal += 1;
            h
        });
        for (wi, form) in cl.heads {
            if let Some(s) = words
                .get_mut(wi)
                .and_then(|w| w.cells.get_mut(head))
                .filter(|s| s.is_empty())
            {
                s.push(form);
            }
        }
        for mut f in cl.frames {
            words
                .iter_mut()
                .filter_map(|w| w.cells.get_mut(f.cell))
                .for_each(Vec::clear);
            f.head = head;
            out.push(f);
        }
    }
    out.sort_by_key(|f| f.cell);
    out
}

/// Emit one-change [`Relation`]s, pooling `(head, after)` across frames sharing
/// a trailing skeleton so small cells inherit harmonic templates (`~ mI`).
pub(crate) fn relations<'s>(
    frames: &[PhraseFrame],
    through: Option<(&Program<'_>, &Classes)>,
) -> Vec<Relation<'s>> {
    let mut harmonic = BTreeMap::new();
    if let Some((laws, classes)) = through.filter(|(_, c)| !c.is_empty()) {
        let mut by_skel: BTreeMap<&str, Vec<&TailPair>> = BTreeMap::new();
        for f in frames {
            if let Frame::After(sk, _) = &f.frame {
                by_skel.entry(sk).or_default().extend(&f.pairs);
            }
        }
        for (s, pairs) in by_skel {
            harmonic.extend(resolve_harmonic(&pairs, laws, classes).map(|t| (s, t)));
        }
    }
    let mut out = Vec::with_capacity(frames.len());
    for f in frames {
        let (Ok(cell), Ok(head)) = (f.cell.try_into(), f.head.try_into()) else {
            continue;
        };
        let new = match &f.frame {
            Frame::Before(b) => format!("{b} ~"),
            Frame::After(sk, def) => format!("~ {}", harmonic.get(sk.as_str()).unwrap_or(def)),
        };
        let counts = vec![(0, u32::try_from(f.pairs.len()).unwrap_or(1).max(1))].into();
        let rules = vec![Rule {
            ending: "".into(),
            counts,
            regular: true,
        }]
        .into();
        let change = Some(Choice {
            side: Side::End,
            rules,
            exceptions: (&[][..]).into(),
        });
        out.push(Relation {
            cell,
            from: vec![head].into(),
            changes: vec![("~".into(), new.into())].into(),
            change,
            listed: false,
            analogy: None,
        });
    }
    out
}

fn mw_cluster(cell: usize, frame: Frame, pairs: Vec<TailPair>, heads: Heads) -> Cluster {
    Cluster {
        existing: None,
        frames: vec![PhraseFrame {
            cell,
            head: 0,
            frame,
            pairs,
        }],
        heads,
        min: cell,
    }
}
fn plain(s: &str, casing: Casing) -> Written {
    Written {
        letters: s.into(),
        stress: None,
        casing,
    }
}
#[allow(clippy::cast_precision_loss)]
fn share(n: usize, d: usize) -> f64 {
    n as f64 / d.max(1) as f64
}
fn skel(o: &Orthography<'_>, s: &str) -> String {
    s.chars()
        .map(|c| if o.is_vowel(c) { '\0' } else { c })
        .collect()
}
fn modal<K: Ord, V>(m: BTreeMap<K, V>, n: fn(&V) -> usize) -> Option<(K, V)> {
    m.into_iter()
        .max_by(|(a, va), (b, vb)| n(va).cmp(&n(vb)).then_with(|| b.cmp(a)))
}

/// Detect a leading exact frame (`before ~`) or trailing exact/harmonic frame
/// (`~ after`) on sparse `cell` (fill <= [`MAX_FILL`], match >= [`FRAME_SHARE`]).
fn detect(o: &Orthography<'_>, c: usize, obs: &[(usize, &Written)], n: usize) -> Option<Cluster> {
    if obs.len() < MIN_OBS || share(obs.len(), n) > MAX_FILL {
        return None;
    }
    let (mut pre, mut suf): (BTreeMap<&str, Vec<_>>, BTreeMap<String, Vec<_>>) = Default::default();
    for &(wi, f) in obs {
        let s = f.letters.as_str();
        if let Some((p, h)) = s.rsplit_once(' ').filter(|(_, h)| !h.is_empty()) {
            pre.entry(p).or_default().push((wi, h, "", f.casing));
        }
        if let Some((h, t)) = s.split_once(' ').filter(|(h, _)| !h.is_empty()) {
            let e = suf.entry(skel(o, t)).or_default();
            e.push((wi, h, t, f.casing));
        }
    }
    suf.retain(|k, _| k.chars().any(|ch| ch != '\0' && ch != ' '));
    let best_pre = modal(pre, Vec::len).map(|(k, v)| (k.to_string(), v));
    for (is_pre, hit) in [(true, best_pre), (false, modal(suf, Vec::len))] {
        let Some((key, rows)) = hit else { continue };
        let ok = rows.len() >= MIN_OBS && share(rows.len(), obs.len()) >= FRAME_SHARE;
        if !ok || rows.first().is_none_or(|r| rows.iter().all(|x| x.1 == r.1)) {
            continue;
        }
        let (mut heads, mut pairs, mut afters) = (Heads::new(), Vec::new(), BTreeMap::new());
        for &(wi, h, a, cs) in &rows {
            heads.insert(wi, plain(h, cs));
            pairs.push(TailPair(h.into(), a.into()));
            *afters.entry(a).or_insert(0usize) += 1;
        }
        let def = modal(afters, |k| *k).map_or_else(String::new, |(a, _)| a.into());
        let frame = if is_pre {
            Frame::Before(key)
        } else {
            Frame::After(key, def)
        };
        return Some(mw_cluster(c, frame, pairs, heads));
    }
    None
}

/// Greedy agglomerative clustering, highest [`MergeRank`] first so `shared >= 2`
/// merges snowball coverage before `shared == 1` merges run. Distinct existing
/// 1-word cells never merge; `shared == 1` requires exact match off `lemma`.
fn merge_clusters(clusters: &mut Vec<Cluster>, lemma: Option<usize>) {
    let rank = |a: &Cluster, b: &Cluster| -> Option<MergeRank> {
        let two_ex = a.existing.is_some() && b.existing.is_some();
        if two_ex || (a.frames.is_empty() && b.frames.is_empty()) {
            return None;
        }
        let (mut shared, mut equal) = (0usize, 0usize);
        for (w, ha) in &a.heads {
            if let Some(hb) = b.heads.get(w) {
                shared += 1;
                equal += usize::from(ha.letters == hb.letters);
            }
        }
        let is_lem = lemma.is_some_and(|l| a.existing == Some(l) || b.existing == Some(l));
        let bad = shared == 0 || (shared == 1 && (equal != 1 || is_lem));
        if bad || share(equal, shared) < SAME_SHARE {
            return None;
        }
        let ex = a.existing.is_some() || b.existing.is_some();
        let (lo, hi) = (Reverse(a.min.min(b.min)), Reverse(a.min.max(b.min)));
        Some(MergeRank(shared, ex, equal, lo, hi))
    };
    loop {
        let mut best: Option<(MergeRank, usize, usize)> = None;
        for (i, ci) in clusters.iter().enumerate() {
            for (j, cj) in clusters.iter().enumerate().skip(i + 1) {
                best = best.max(rank(ci, cj).map(|r| (r, i, j)));
            }
        }
        let Some((_, k, d)) = best.filter(|b| b.2 < clusters.len()) else {
            break;
        };
        let drop = clusters.remove(d);
        let Some(cl) = clusters.get_mut(k) else { break };
        cl.existing = cl.existing.or(drop.existing);
        cl.frames.extend(drop.frames);
        for (wi, form) in drop.heads {
            cl.heads.entry(wi).or_insert(form);
        }
    }
}

/// Replace alternating vowels in a pooled trailing clitic with the smallest
/// harmony class covering them, keeping it only if it beats the modal literal.
fn resolve_harmonic(pairs: &[&TailPair], laws: &Program<'_>, classes: &Classes) -> Option<String> {
    let mut surfaces: BTreeMap<&str, usize> = BTreeMap::new();
    for TailPair(_, a) in pairs {
        *surfaces.entry(a).or_default() += 1;
    }
    let len = pairs.first().map_or(0, |p| p.1.chars().count());
    if surfaces.len() < 2 || len == 0 {
        return None;
    }
    let best_lit = share(surfaces.values().copied().max().unwrap_or(0), pairs.len());
    let mut cand = String::with_capacity(len);
    for pos in 0..len {
        let mut counts: BTreeMap<char, usize> = BTreeMap::new();
        for (&s, &n) in &surfaces {
            if let Some(ch) = s.chars().nth(pos) {
                *counts.entry(ch).or_default() += n;
            }
        }
        let cov = |(c, v): &(char, Vec<char>)| {
            counts
                .keys()
                .all(|k| v.contains(k))
                .then_some((v.len(), *c))
        };
        let cl = (counts.len() > 1).then(|| classes.iter().filter_map(cov).min().map(|x| x.1));
        cand.push(
            cl.flatten()
                .or_else(|| modal(counts, |n| *n).map(|x| x.0))?,
        );
    }
    let tmpl = format!("~ {cand}");
    let hit = |TailPair(h, a): &&TailPair| {
        pattern::unmarked(&laws.apply(&pattern::fill_marked(&tmpl, &[h]))).0 == format!("{h} {a}")
    };
    let got = share(pairs.iter().copied().filter(hit).count(), pairs.len());
    (cand.chars().any(char::is_uppercase) && got > best_lit && got >= FRAME_SHARE).then_some(cand)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flexion::{Casing, Orthography};

    fn word(lemma: &str, cells: &str) -> Word {
        let cell = |s: &str| {
            (!s.is_empty())
                .then(|| plain(s, Casing::Lower))
                .into_iter()
                .collect()
        };
        Word::for_test(lemma.into(), cells.split('|').map(cell).collect())
    }

    fn shape(cells: usize, lemma_cell: Option<usize>) -> Shape {
        Shape {
            cells,
            lemma_cell,
            capitalized: false,
            inherent: vec![],
            coordinates: (0..cells).map(|c| vec![c as u16]).collect(),
            max_words: None,
            names: (0..cells).map(|c| format!("c{c}")).collect(),
            marks: None,
            part: "verb".into(),
            parts: vec![],
            closed: false,
            stated_length: "",
        }
    }

    #[test]
    fn frame_detection_handles_harmony_skeleton_and_skips_mixed_or_dense_cells() {
        let o = Orthography {
            vowels: "aeıioöuü",
            ..Orthography::default()
        };
        let mut words = vec![
            word("almak", "almak|alır mı|alacak|no al"),
            word("gelmek", "gelmek|gelir mi|gelir idi|no gel"),
            word("görmek", "görmek|görür mü|görecek|no gör"),
            word("kalmak", "kalmak|kalır mı|kalır idi|no kal"),
            word("bilmek", "bilmek|||no bil"),
            word("vermek", "vermek|||no ver"),
            word("satmak", "satmak|||"),
        ];
        let mut sh = shape(4, Some(0));
        let frames = factor(&o, &mut words, &mut sh);
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].cell, 1);
        assert!(matches!(&frames[0].frame, Frame::After(skel, _) if skel == "m\0"));
        assert!(words.iter().take(4).all(|w| !w.cells[2].is_empty()));
        assert!(words.iter().take(6).all(|w| !w.cells[3].is_empty()));
    }

    #[test]
    fn pools_into_existing_and_internal_head_cells() {
        let o = Orthography {
            vowels: "aeiouyäö",
            ..Orthography::default()
        };
        let mut words = vec![
            word("a", "aa|anut||olemme aneet|"),
            word("b", "ba|bnut|oli bnut|olemme bneet|eivät olisi bneet"),
            word("c", "ca||oli cnut|olemme cneet|eivät olisi cneet"),
            word("d", "da|dnut|oli dnut||eivät olisi dneet"),
            word("e", "ea||||"),
            word("f", "fa||||"),
        ];
        let mut sh = shape(5, Some(0));
        let frames = factor(&o, &mut words, &mut sh);
        let head = |c| frames.iter().find(|f| f.cell == c).map(|f| f.head);
        assert_eq!((frames.len(), sh.cells), (3, 6));
        assert_eq!((head(2), head(3), head(4)), (Some(1), Some(5), Some(5)));
        let got = |w: usize, c: usize| words[w].cells[c].first().map(|x| x.letters.as_str());
        assert_eq!(
            (got(2, 1), got(0, 5), got(3, 5)),
            (Some("cnut"), Some("aneet"), Some("dneet"))
        );
        assert!(
            words
                .iter()
                .all(|w| w.cells[2..5].iter().all(Vec::is_empty))
        );
    }

    #[test]
    fn emitted_relations_rebuild_fixed_and_harmonic_training_forms() {
        let o = Orthography {
            vowels: "aeıioöuü",
            ..Orthography::default()
        };
        let mut words = vec![
            word("almak", "almak|alacak|alacak mı||no alacak"),
            word("gelmek", "gelmek|gelecek|gelecek mi|gelecek mi|no gelecek"),
            word("görmek", "görmek|görecek|görecek mi|görecek mi|no görecek"),
            word("kalmak", "kalmak|kalacak|kalacak mı||no kalacak"),
            word("bilmek", "bilmek||||"),
            word("vermek", "vermek||||"),
            word("satmak", "satmak||||"),
        ];
        let mut sh = shape(5, Some(0));
        let frames = factor(&o, &mut words, &mut sh);
        assert_eq!(sh.cells, 5);
        let map = "ei ii ıı aı öü üü ou uu"
            .split_whitespace()
            .filter_map(|p| Some(('I', Some(p.chars().next()?), p.chars().nth(1)?)))
            .chain([('I', None, 'i')])
            .collect();
        let rules = crate::laws::compile(&[crate::laws::Change::Harmony {
            tier: "eiıaöüou".chars().collect(),
            map,
            adjacent: false,
        }])
        .expect("harmony program");
        let rels = relations(&frames, Some((&rules, &[('I', "iıüu".chars().collect())])));
        let told = |c, h| {
            rels.iter()
                .find(|r| r.cell == c)?
                .told(h, 0.0, Some(&rules))
                .map(|t| t.0)
        };
        assert_eq!(told(3, "alacak").as_deref(), Some("alacak mı"));
        assert_eq!(told(3, "gelecek").as_deref(), Some("gelecek mi"));
        assert_eq!(told(4, "alacak").as_deref(), Some("no alacak"));
    }
}
