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

const MIN_OBS: usize = 2; // Direct frame proof; n == 1 matches sibling frames.
const MAX_FILL: f64 = 0.60; // Sparse SIGMORPHON (1-54%) vs dense Wiktionary (68-100%).
const FRAME_SHARE: f64 = 0.80; // Min modal frame share (rejects ~40% Russian future).
const SAME_SHARE: f64 = 0.95; // Min 1-word share to treat an existing cell as a head pool.

type Heads = BTreeMap<usize, Written>;
type Pair = (String, String);

/// Leading literal words (`before`) or trailing `(vowel_skeleton, modal_surface)`.
enum Frame {
    Before(String),
    After(String, String),
}

fn want(f: &Frame, h: &str, a: &str) -> String {
    match f {
        Frame::Before(b) => format!("{b} {h}"),
        Frame::After(_, _) => format!("{h} {a}"),
    }
}

/// A factored multi-word cell ready to emit a one-change [`Relation`].
pub(crate) struct PhraseFrame {
    pub(crate) cell: u16,
    head: u16,
    frame: Frame,
    pairs: Vec<Pair>,
    cleared: Vec<(usize, String)>,
}

/// Restore cleared training forms into `usual` for unemitted frames.
pub(crate) fn restore<'a>(f: &'a PhraseFrame, usual: &mut [Vec<Option<&'a str>>]) {
    for (wi, form) in &f.cleared {
        if let Some(s) = usual
            .get_mut(*wi)
            .and_then(|r| r.get_mut(usize::from(f.cell)))
        {
            *s = Some(form.as_str());
        }
    }
}

/// Cells whose stripped heads agree; at most one existing 1-word cell each.
struct Cluster {
    existing: Option<usize>,
    frames: Vec<(usize, Frame, Vec<Pair>)>,
    heads: Heads,
    min: usize,
}

/// Factor sparse word-framed multi-word cells in `words`, pooling heads into
/// existing 1-word cells or appended internal head cells in `sh`.
pub(crate) fn factor(o: &Orthography<'_>, words: &mut [Word], sh: &mut Shape) -> Vec<PhraseFrame> {
    let single = words.iter().filter(|w| !w.letters.contains(' ')).count();
    if sh.cells == 0 || single < MIN_OBS {
        return Vec::new();
    }
    let (mut clusters, mut singles, mut any_mw) = (Vec::new(), Vec::new(), false);
    for c in 0..sh.cells {
        let (mut obs, mut one_w) = (Vec::new(), 0usize);
        for (wi, w) in words.iter().enumerate() {
            if !w.letters.contains(' ')
                && let Some(f) = w.cells.get(c).and_then(|fs| fs.first())
            {
                one_w += usize::from(!f.letters.contains(' '));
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
        if !obs.is_empty() && share(one_w, obs.len()) >= SAME_SHARE {
            let heads = obs
                .iter()
                .map(|&(i, f)| (i, plain(&f.letters, f.casing)))
                .collect();
            clusters.push(Cluster {
                existing: Some(c),
                frames: vec![],
                heads,
                min: c,
            });
        }
    }
    if !any_mw {
        return Vec::new();
    }
    // Second pass: match `n == 1` cells against frames proved by sibling cells.
    let (mut pre, mut suf) = (BTreeSet::new(), BTreeSet::new());
    for (_, frame, _) in clusters.iter().flat_map(|cl| &cl.frames) {
        match frame {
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
        let heads = Heads::from([(wi, plain(h, f.casing))]);
        matched.push(mw_cluster(c, frame, vec![(h.into(), a.into())], heads));
    }
    clusters.extend(matched);
    clusters.sort_by_key(|cl| cl.min);
    merge_clusters(&mut clusters, sh.lemma_cell);

    let base_dims = sh.coordinates.iter().map(Vec::len).max().unwrap_or(0);
    let (mut internal, mut out) = (0usize, Vec::new());
    for cl in clusters.into_iter().filter(|c| !c.frames.is_empty()) {
        let Ok(head_u16) = u16::try_from(cl.existing.unwrap_or(sh.cells)) else {
            continue;
        };
        if cl.frames.iter().any(|(c, _, _)| u16::try_from(*c).is_err()) {
            continue;
        }
        let head = usize::from(head_u16);
        if cl.existing.is_none() {
            let id = u16::try_from(internal).unwrap_or(u16::MAX);
            // Duplicated id keeps dummies >= 2 dims apart; lone cells keep their coords.
            let mut coords = vec![u16::MAX; base_dims];
            coords.extend([id, id]);
            if let [(only, _, _)] = cl.frames.as_slice()
                && let Some(s) = sh.coordinates.get_mut(*only)
            {
                std::mem::swap(s, &mut coords);
            }
            sh.cells += 1;
            sh.names.push(format!("head_{internal}"));
            sh.coordinates.push(coords);
            words.iter_mut().for_each(|w| w.cells.push(Vec::new()));
            internal += 1;
        }
        for (wi, form) in cl.heads {
            if let Some(s) = words.get_mut(wi).and_then(|w| w.cells.get_mut(head))
                && s.is_empty()
            {
                s.push(form);
            }
        }
        for (c, frame, pairs) in cl.frames {
            let Ok(cell) = u16::try_from(c) else { continue };
            let mut cleared = Vec::new();
            for (wi, w) in words.iter_mut().enumerate() {
                if let Some(slot) = w.cells.get_mut(c) {
                    cleared.extend(slot.first().map(|x| (wi, x.letters.clone())));
                    slot.clear();
                }
            }
            out.push(PhraseFrame {
                cell,
                head: head_u16,
                frame,
                pairs,
                cleared,
            });
        }
    }
    out.sort_by_key(|f| f.cell);
    out
}

/// Emit one-change [`Relation`]s. Pooled evidence across frames sharing a
/// trailing skeleton only proposes a harmonic template; each cell must
/// reproduce every supporting row of its own frame (trying the proposal, then
/// the local literal), or it is left unfactored.
pub(crate) fn relations<'s>(
    frames: &[PhraseFrame],
    through: Option<(&Program<'_>, &Classes)>,
) -> Vec<Relation<'s>> {
    let mut harmonic = BTreeMap::new();
    if let Some((laws, classes)) = through.filter(|(_, c)| !c.is_empty()) {
        let mut by_skel: BTreeMap<&str, Vec<&Pair>> = BTreeMap::new();
        for f in frames {
            if let Frame::After(sk, _) = &f.frame {
                by_skel.entry(sk).or_default().extend(&f.pairs);
            }
        }
        for (s, pairs) in by_skel {
            harmonic.extend(resolve_harmonic(&pairs, laws, classes).map(|t| (s, t)));
        }
    }
    let laws = through.map(|(l, _)| l);
    let mut out = Vec::with_capacity(frames.len());
    for f in frames {
        let ok = |n: &str| {
            f.pairs
                .iter()
                .all(|(h, a)| render(n, h, laws) == want(&f.frame, h, a))
        };
        let new = match &f.frame {
            Frame::Before(b) => Some(format!("{b} ~")).filter(|n| ok(n)),
            Frame::After(sk, def) => harmonic
                .get(sk.as_str())
                .map(|t| format!("~ {t}"))
                .filter(|n| ok(n))
                .or_else(|| Some(format!("~ {def}")).filter(|n| ok(n))),
        };
        let Some(new) = new else { continue };
        let n = u32::try_from(f.pairs.len()).unwrap_or(1).max(1);
        let rule = Rule {
            ending: "".into(),
            counts: vec![(0, n)].into(),
            regular: true,
        };
        out.push(Relation {
            cell: f.cell,
            from: vec![f.head].into(),
            changes: vec![("~".into(), new.into())].into(),
            change: Some(Choice {
                side: Side::End,
                rules: vec![rule].into(),
                exceptions: (&[][..]).into(),
            }),
            listed: false,
            analogy: None,
        });
    }
    out
}

fn render(new: &str, head: &str, laws: Option<&Program<'_>>) -> String {
    let lawful = |c: char| c.is_uppercase() || c == pattern::FRONT;
    match laws.filter(|_| new.chars().any(lawful)) {
        None => pattern::fill(new, &[head]),
        Some(laws) => pattern::unmarked(&laws.apply(&pattern::fill_marked(new, &[head]))).0,
    }
}

fn mw_cluster(cell: usize, frame: Frame, pairs: Vec<Pair>, heads: Heads) -> Cluster {
    Cluster {
        existing: None,
        frames: vec![(cell, frame, pairs)],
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
            suf.entry(skel(o, t))
                .or_default()
                .push((wi, h, t, f.casing));
        }
    }
    suf.retain(|k, _| k.chars().any(|ch| ch != '\0' && ch != ' '));
    let best_pre = modal(pre, Vec::len).map(|(k, v)| (k.to_string(), v));
    for (is_pre, hit) in [(true, best_pre), (false, modal(suf, Vec::len))] {
        let Some((key, rows)) = hit else { continue };
        if rows.len() < MIN_OBS
            || share(rows.len(), obs.len()) < FRAME_SHARE
            || rows.first().is_none_or(|r| rows.iter().all(|x| x.1 == r.1))
        {
            continue;
        }
        let (mut heads, mut pairs, mut afters) = (Heads::new(), Vec::new(), BTreeMap::new());
        for &(wi, h, a, cs) in &rows {
            heads.insert(wi, plain(h, cs));
            pairs.push((h.into(), a.into()));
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

/// Greedy agglomerative clustering by `(shared, has_existing, -lo, -hi)`.
/// Rejects any merge whose heads conflict; `shared == 1` requires non-`lemma`.
fn merge_clusters(clusters: &mut Vec<Cluster>, lemma: Option<usize>) {
    let rank = |a: &Cluster, b: &Cluster| {
        if (a.existing.is_some() && b.existing.is_some())
            || (a.frames.is_empty() && b.frames.is_empty())
        {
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
        if shared == 0 || equal != shared || (shared == 1 && is_lem) {
            return None;
        }
        let ex = a.existing.is_some() || b.existing.is_some();
        Some((
            shared,
            ex,
            Reverse(a.min.min(b.min)),
            Reverse(a.min.max(b.min)),
        ))
    };
    loop {
        let mut best = None;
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
fn resolve_harmonic(pairs: &[&Pair], laws: &Program<'_>, classes: &Classes) -> Option<String> {
    let mut surfaces: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, a) in pairs {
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
    let hit = |(h, a): &&Pair| render(&tmpl, h, Some(laws)) == format!("{h} {a}");
    let got = share(pairs.iter().copied().filter(hit).count(), pairs.len());
    (cand.chars().any(char::is_uppercase) && got > best_lit && got >= FRAME_SHARE).then_some(cand)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ortho(vowels: &'static str) -> Orthography<'static> {
        Orthography {
            vowels,
            ..Default::default()
        }
    }
    fn word(cells: &str) -> Word {
        let lem = cells.split('|').next().unwrap_or("");
        let f = |s: &str| (!s.is_empty()).then(|| plain(s, Casing::Lower)).into_iter();
        let cs = cells.split('|').map(|s| f(s).collect()).collect();
        Word::for_test(lem.into(), cs)
    }
    fn shape(cells: usize) -> Shape {
        Shape {
            cells,
            lemma_cell: Some(0),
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
    fn detection_and_pooling_handle_harmony_fill_existing_and_internal_heads() {
        let mut ws = [
            "almak|alır mı|alacak|no al",
            "gelmek|gelir mi|gelir idi|no gel",
            "görmek|görür mü|görecek|no gör",
            "kalmak|kalır mı|kalır idi|no kal",
            "bilmek|||no bil",
            "vermek|||no ver",
            "satmak|||",
        ]
        .map(word);
        let fs = factor(&ortho("aeıioöuü"), &mut ws, &mut shape(4));
        assert_eq!(fs.len(), 1);
        assert!(matches!((fs[0].cell, &fs[0].frame), (1, Frame::After(s, _)) if s == "m\0"));
        assert!(ws[..4].iter().all(|w| !w.cells[2].is_empty()));
        assert!(ws[..6].iter().all(|w| !w.cells[3].is_empty()));

        let mut ws = [
            "aa|anut||olemme aneet|",
            "ba|bnut|oli bnut|olemme bneet|eivät olisi bneet",
            "ca||oli cnut|olemme cneet|eivät olisi cneet",
            "da|dnut|oli dnut||eivät olisi dneet",
            "ea||||",
            "fa||||",
        ]
        .map(word);
        let mut sh = shape(5);
        let fs = factor(&ortho("aeiouyäö"), &mut ws, &mut sh);
        let hd = |c| fs.iter().find(|f| f.cell == c).map(|f| f.head);
        let g = |w: usize, c: usize| ws[w].cells[c].first().map(|x| x.letters.as_str());
        assert_eq!(
            (fs.len(), sh.cells, hd(2), hd(3), hd(4)),
            (3, 6, Some(1), Some(5), Some(5))
        );
        assert_eq!(
            [g(2, 1), g(0, 5), g(3, 5)],
            [Some("cnut"), Some("aneet"), Some("dneet")]
        );
        assert!(ws.iter().all(|w| w.cells[2..5].iter().all(Vec::is_empty)));
    }

    #[test]
    fn emitted_relations_rebuild_all_supporting_rows_and_reject_mismatches() {
        let o = ortho("aeıioöuü");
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
        .expect("harmony");
        let cls = [('I', "iıüu".chars().collect())];
        let run = |rows: &[&str], l: bool| {
            let mut ws: Vec<_> = rows.iter().copied().map(word).collect();
            let fs = factor(&o, &mut ws, &mut shape(5));
            let rs = relations(&fs, l.then_some((&rules, cls.as_slice())));
            (fs, rs)
        };
        let chk = |rs: &[Relation<'_>], c, h, l: bool, w: Option<&str>| {
            let r = rs.iter().find(|r| r.cell == c);
            let got = r.and_then(|r| r.told(h, 0.0, l.then_some(&rules)));
            assert_eq!(got.map(|x| x.0).as_deref(), w);
        };
        let base = [
            "almak|alacak|alacak mı||no alacak",
            "gelmek|gelecek|gelecek mi|gelecek mi|no gelecek",
            "görmek|görecek|görecek mi|görecek mi|no görecek",
            "kalmak|kalacak|kalacak mı||no kalacak",
            "bilmek||||",
            "vermek||||",
            "satmak||||",
        ];
        let (fs, rs) = run(&base, true);
        assert_eq!(rs.len(), 3);
        for f in &fs {
            for (h, a) in &f.pairs {
                let w = want(&f.frame, h, a);
                chk(&rs, f.cell, h, true, Some(&w));
            }
        }
        chk(&rs, 3, "alacak", true, Some("alacak mı"));
        let (mut mis, mut fix) = (base, base);
        mis[2] = "görmek|görecek|görecek mı|görecek mi|no görecek";
        fix[0] = "almak|alacak|alacak mı|alacak mi|no alacak";
        fix[2] = "görmek|görecek|görecek mi||no görecek";
        for (rows, l, c, h, w) in [
            (&base, false, 2, "alacak", None),
            (&base, false, 3, "gelecek", Some("gelecek mi")),
            (&mis, true, 2, "görecek", None),
            (&mis, true, 3, "görecek", Some("görecek mi")),
            (&fix, true, 2, "alacak", Some("alacak mı")),
            (&fix, true, 3, "alacak", Some("alacak mi")),
            (&fix, true, 3, "gelecek", Some("gelecek mi")),
        ] {
            chk(&run(rows, l).1, c, h, l, w);
        }
    }

    #[test]
    fn rejects_conflicting_head_merge_and_unrepresentable_head() {
        let o = Orthography::default();
        for (n, ex, h) in [(40usize, "went", "gone"), (34, "se va", "vaya")] {
            let row = |i| match i {
                0..19 => format!("l{i}|h{i}|no h{i}"),
                19 => format!("l19|{ex}|no {h}"),
                _ => format!("l{i}||"),
            };
            let mut ws: Vec<_> = (0..n).map(|i| word(&row(i))).collect();
            let rs = relations(&factor(&o, &mut ws, &mut shape(3)), None);
            let rel = rs.iter().find(|r| r.cell == 2).expect("rel");
            let ret = &ws[19].cells[usize::from(rel.from[0])][0].letters;
            let want = format!("no {h}");
            assert_eq!(rel.told(ret, 0.0, None).map(|x| x.0), Some(want));
        }
        let n = usize::from(u16::MAX) + 1;
        let mut ws = ["l0|no h0", "l1|no h1", "l2|", "l3|"].map(word);
        ws.iter_mut().for_each(|w| w.cells.resize(n, vec![]));
        let mut sh = shape(n);
        let fs = factor(&o, &mut ws, &mut sh);
        assert_eq!((fs.len(), relations(&fs, None).len(), sh.cells), (0, 0, n));
        assert_eq!(ws[0].cells[1][0].letters, "no h0");
    }
}
