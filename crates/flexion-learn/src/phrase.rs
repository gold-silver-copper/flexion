//! Sparse multi-word cells as fixed/harmonic frames around pooled head words.
//! Analytic cells (`eivät olisi ~`, `~ olacak mıyız`, `no ~`) pool their heads
//! into an existing or appended internal head cell and emit one-change [`Relation`]s.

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
/// `(is_leading, literal_or_vowel_skeleton)`.
type Frame = (bool, String);
type Raw = Cluster<(usize, Frame, Vec<Pair>)>;

/// Cells whose stripped heads agree; at most one existing 1-word cell each:
/// `(existing_cell, frames, heads, min_cell)`.
struct Cluster<F>(Option<usize>, Vec<F>, Heads, usize);

fn scan(o: &Orthography<'_>, words: &[Word], sh: &Shape) -> Vec<Raw> {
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
            if let Some(hit) = detect(o, c, &obs, single) {
                any_mw = true;
                clusters.push(hit);
                continue;
            }
            if let &[(wi, f)] = obs.as_slice()
                && f.letters.contains(' ')
            {
                singles.push((c, wi, f));
            }
        }
        if !obs.is_empty() && share(one_w, obs.len()) >= SAME_SHARE {
            let hs = obs
                .iter()
                .map(|&(i, f)| (i, plain(&f.letters, f.casing)))
                .collect();
            clusters.push(Cluster(Some(c), vec![], hs, c));
        }
    }
    if !any_mw {
        return Vec::new();
    }
    // Second pass: match `n == 1` cells against frames proved by sibling cells.
    let (mut pre, mut suf) = (BTreeSet::new(), BTreeSet::new());
    for (_, (is_pre, key), _) in clusters.iter().flat_map(|c| &c.1) {
        if *is_pre {
            pre.insert(key.as_str())
        } else {
            suf.insert(key.as_str())
        };
    }
    let mut matched = Vec::new();
    for (c, wi, f) in singles {
        let Some(ch) = words.get(wi).and_then(|w| w.letters.chars().next()) else {
            continue;
        };
        let (s, ok) = (f.letters.as_str(), |h: &str| h.starts_with(ch));
        let (h, frame, a) = match (s.rsplit_once(' '), s.split_once(' ')) {
            (Some((p, h)), _) if ok(h) && pre.contains(p) => (h, (true, p.into()), ""),
            (_, Some((h, t))) if ok(h) && suf.contains(skel(o, t).as_str()) => {
                (h, (false, skel(o, t)), t)
            }
            _ => continue,
        };
        let hs = Heads::from([(wi, plain(h, f.casing))]);
        matched.push(Cluster(
            None,
            vec![(c, frame, vec![(h.into(), a.into())])],
            hs,
            c,
        ));
    }
    clusters.extend(matched);
    clusters
}

/// Whether any candidate phrase frame needs learned harmony laws to resolve.
pub(crate) fn needs_laws(o: &Orthography<'_>, words: &[Word], sh: &Shape) -> bool {
    let mut by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, (pre, key), ps) in scan(o, words, sh).into_iter().flat_map(|c| c.1) {
        if (pre && key.chars().any(lawful)) || (!pre && ps.iter().any(|p| p.1.chars().any(lawful)))
        {
            return true;
        }
        if !pre {
            by.entry(key)
                .or_default()
                .extend(ps.into_iter().map(|p| p.1));
        }
    }
    by.values().any(|s| s.len() >= 2)
}

/// Factor sparse word-framed multi-word cells in `words` and emit their
/// [`Relation`]s, validating every supporting row before clustering or mutation.
pub(crate) fn factor<'s>(
    o: &Orthography<'_>,
    words: &mut [Word],
    sh: &mut Shape,
    through: Option<(&Program<'_>, &Classes)>,
) -> Vec<Relation<'s>> {
    let clusters = scan(o, words, sh);
    let mut harmonic = BTreeMap::new();
    if let Some((laws, classes)) = through.filter(|(_, c)| !c.is_empty()) {
        let mut by_skel: BTreeMap<&str, Vec<&Pair>> = BTreeMap::new();
        for (_, (pre, sk), pairs) in clusters.iter().flat_map(|c| &c.1) {
            if !*pre {
                by_skel.entry(sk).or_default().extend(pairs);
            }
        }
        for (s, pairs) in by_skel {
            harmonic.insert(s.to_owned(), resolve_harmonic(&pairs, laws, classes));
        }
    }
    let laws = through.map(|(l, _)| l);
    let mut valid: Vec<Cluster<(usize, String, usize)>> = clusters
        .into_iter()
        .filter_map(|mut c| {
            let frames = match c.1.pop() {
                None => Vec::new(),
                Some((i, f, ps)) => vec![(i, resolve(&f, &ps, &harmonic, laws)?, ps.len())],
            };
            Some(Cluster(c.0, frames, c.2, c.3))
        })
        .collect();
    valid.sort_by_key(|c| c.3);
    merge_clusters(&mut valid, sh.lemma_cell);

    let base_dims = sh.coordinates.iter().map(Vec::len).max().unwrap_or(0);
    let (mut internal, mut out) = (0usize, Vec::new());
    for c in valid.into_iter().filter(|c| !c.1.is_empty()) {
        let Ok(head_u16) = u16::try_from(c.0.unwrap_or(sh.cells)) else {
            continue;
        };
        if c.1.iter().any(|(i, _, _)| u16::try_from(*i).is_err()) {
            continue;
        }
        let head = usize::from(head_u16);
        if c.0.is_none() {
            let id = u16::try_from(internal).unwrap_or(u16::MAX);
            // Duplicated id keeps dummies >= 2 dims apart; lone cells keep their coords.
            let mut coords = vec![u16::MAX; base_dims];
            coords.extend([id, id]);
            if let [(only, _, _)] = c.1.as_slice()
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
        for (wi, form) in c.2 {
            if let Some(s) = words.get_mut(wi).and_then(|w| w.cells.get_mut(head))
                && s.is_empty()
            {
                s.push(form);
            }
        }
        for (ci, new, count) in c.1 {
            let Ok(cell) = u16::try_from(ci) else {
                continue;
            };
            for w in words.iter_mut() {
                if let Some(s) = w.cells.get_mut(ci) {
                    s.clear();
                }
            }
            let rule = Rule {
                ending: "".into(),
                counts: vec![(0, u32::try_from(count).unwrap_or(1).max(1))].into(),
                regular: true,
            };
            out.push(Relation {
                cell,
                from: vec![head_u16].into(),
                changes: vec![("~".into(), new.into())].into(),
                change: Some(Choice {
                    side: Side::End,
                    rules: vec![rule].into(),
                    exceptions: (&[][..]).into(),
                    cues: (&[][..]).into(),
                }),
                listed: false,
                analogy: None,
            });
        }
    }
    out.sort_by_key(|r| r.cell);
    out
}

fn resolve(
    (pre, key): &Frame,
    pairs: &[Pair],
    harm: &BTreeMap<String, Vec<String>>,
    laws: Option<&Program<'_>>,
) -> Option<String> {
    let ok = |n: &str| {
        pairs.iter().all(|(h, a)| {
            let (x, y) = if *pre { (key, h) } else { (h, a) };
            render(n, h, laws) == format!("{x} {y}")
        })
    };
    if *pre {
        return Some(format!("{key} ~")).filter(|n| ok(n));
    }
    harm.get(key.as_str())
        .into_iter()
        .flatten()
        .map(|t| format!("~ {t}"))
        .chain(pairs.first().map(|(_, a)| format!("~ {a}")))
        .find(|n| ok(n))
}

fn lawful(c: char) -> bool {
    c.is_uppercase() || c == pattern::FRONT
}

fn render(new: &str, head: &str, laws: Option<&Program<'_>>) -> String {
    match laws.filter(|_| new.chars().any(lawful)) {
        None => pattern::fill(new, &[head]),
        Some(laws) => pattern::unmarked(&laws.apply(&pattern::fill_marked(new, &[head]))).0,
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
fn detect(o: &Orthography<'_>, c: usize, obs: &[(usize, &Written)], n: usize) -> Option<Raw> {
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
        let (mut heads, mut pairs) = (Heads::new(), Vec::new());
        for &(wi, h, a, cs) in &rows {
            heads.insert(wi, plain(h, cs));
            pairs.push((h.into(), a.into()));
        }
        return Some(Cluster(None, vec![(c, (is_pre, key), pairs)], heads, c));
    }
    None
}

/// Greedy agglomerative clustering by `(shared, has_existing, -lo, -hi)`.
/// Rejects any merge whose heads conflict; `shared == 1` requires non-`lemma`.
fn merge_clusters<F>(clusters: &mut Vec<Cluster<F>>, lemma: Option<usize>) {
    let rank = |a: &Cluster<F>, b: &Cluster<F>| {
        if (a.0.is_some() && b.0.is_some()) || (a.1.is_empty() && b.1.is_empty()) {
            return None;
        }
        let (mut shared, mut equal) = (0usize, 0usize);
        for (w, ha) in &a.2 {
            if let Some(hb) = b.2.get(w) {
                shared += 1;
                equal += usize::from(ha.letters == hb.letters);
            }
        }
        let is_lem = lemma.is_some_and(|l| a.0 == Some(l) || b.0 == Some(l));
        if shared == 0 || equal != shared || (shared == 1 && is_lem) {
            return None;
        }
        let (ex, lo, hi) = (a.0.is_some() || b.0.is_some(), a.3.min(b.3), a.3.max(b.3));
        Some((shared, ex, Reverse(lo), Reverse(hi)))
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
        let Some(c) = clusters.get_mut(k) else { break };
        c.0 = c.0.or(drop.0);
        c.1.extend(drop.1);
        for (wi, form) in drop.2 {
            c.2.entry(wi).or_insert(form);
        }
    }
}

/// Candidate harmonic templates for a pooled trailing clitic in `(size, class)`
/// order, keeping those that beat the modal literal (`>= FRAME_SHARE`).
fn resolve_harmonic(pairs: &[&Pair], laws: &Program<'_>, classes: &Classes) -> Vec<String> {
    let mut surfaces: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, a) in pairs {
        *surfaces.entry(a).or_default() += 1;
    }
    let len = pairs.first().map_or(0, |p| p.1.chars().count());
    if surfaces.len() < 2 || len == 0 {
        return Vec::new();
    }
    let best_lit = share(surfaces.values().copied().max().unwrap_or(0), pairs.len());
    let mut cands = vec![String::with_capacity(len)];
    for pos in 0..len {
        let mut counts: BTreeMap<char, usize> = BTreeMap::new();
        for (&s, &n) in &surfaces {
            if let Some(ch) = s.chars().nth(pos) {
                *counts.entry(ch).or_default() += n;
            }
        }
        let mut opts: BTreeSet<_> = classes
            .iter()
            .filter(|(_, v)| counts.len() > 1 && counts.keys().all(|k| v.contains(k)))
            .map(|(c, v)| (v.len(), *c))
            .collect();
        if opts.is_empty() {
            opts.extend(modal(counts, |n| *n).map(|(c, _)| (0, c)));
        }
        cands = cands
            .iter()
            .flat_map(|s| opts.iter().map(move |(_, c)| format!("{s}{c}")))
            .take(64)
            .collect();
    }
    cands.retain(|c| {
        let tmpl = format!("~ {c}");
        let hit = |(h, a): &&Pair| render(&tmpl, h, Some(laws)) == format!("{h} {a}");
        let got = share(pairs.iter().copied().filter(hit).count(), pairs.len());
        c.chars().any(char::is_uppercase) && got > best_lit && got >= FRAME_SHARE
    });
    cands
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(cells: &str) -> Word {
        let lem = cells.split('|').next().unwrap_or("");
        let f = |s: &str| (!s.is_empty()).then(|| plain(s, Casing::Lower)).into_iter();
        Word::for_test(
            lem.into(),
            cells.split('|').map(|s| f(s).collect()).collect(),
        )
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
            relatives: Vec::new(),
        }
    }

    #[test]
    fn pooling_uses_existing_and_internal_heads() {
        let mut ws = [
            "aa|anut||olemme aneet|",
            "ba|bnut|oli bnut|olemme bneet|eivät olisi bneet",
            "ca||oli cnut|olemme cneet|eivät olisi cneet",
            "da|dnut|oli dnut||eivät olisi dneet",
            "ea||||",
            "fa||||",
        ]
        .map(word);
        let o = ortho("aeiouyäö");
        let mut sh = shape(5);
        assert!(!needs_laws(&o, &ws, &sh));
        let rs = factor(&o, &mut ws, &mut sh, None);
        let hd = |c| rs.iter().find(|r| r.cell == c).map(|r| r.from[0]);
        let g = |w: usize, c: usize| ws[w].cells[c].first().map(|x| x.letters.as_str());
        assert_eq!((rs.len(), sh.cells, hd(2)), (3, 6, Some(1)));
        assert_eq!((hd(3), hd(4)), (Some(5), Some(5)));
        assert_eq!(
            [g(2, 1), g(0, 5), g(3, 5)],
            [Some("cnut"), Some("aneet"), Some("dneet")]
        );
        assert!(ws.iter().all(|w| w.cells[2..5].iter().all(Vec::is_empty)));
    }

    fn ortho(vowels: &str) -> Orthography<'_> {
        Orthography {
            vowels,
            ..Default::default()
        }
    }
    fn harm(c: char, tier: &str, out: &str) -> crate::laws::Change {
        let mut map = vec![(c, None, 'i')];
        map.extend(tier.chars().zip(out.chars()).map(|(k, v)| (c, Some(k), v)));
        crate::laws::Change::Harmony {
            tier: tier.chars().collect(),
            map,
            adjacent: false,
        }
    }

    #[test]
    fn emitted_relations_rebuild_all_supporting_rows_and_reject_mismatches() {
        let o = ortho("aeıioöuü");
        let law = harm('I', "eiıaöüou", "iiııüüuu");
        let (rules, cls) = (
            crate::laws::compile(&[law]).expect("harmony"),
            [('I', "iıüu".chars().collect())],
        );
        let run = |rows: &[&str], l: bool| {
            let mut ws: Vec<_> = rows.iter().copied().map(word).collect();
            let mut sh = shape(rows[0].split('|').count());
            let rs = factor(&o, &mut ws, &mut sh, l.then_some((&rules, cls.as_slice())));
            (ws, sh, rs)
        };
        let chk = |rs: &[Relation<'_>], c, h, l: bool, w| {
            let r = rs.iter().find(|r| r.cell == c);
            let got = r.and_then(|r| r.told(h, 0.0, l.then_some(&rules)));
            assert_eq!(got.map(|x| x.0).as_deref(), w);
        };
        // Cells 5 (mixed 50% 1-word) and 6 (fill 6/7 > 60%) stay unfactored.
        let base = [
            "almak|alacak|alacak mı||no alacak|alacak|no al",
            "gelmek|gelecek|gelecek mi|gelecek mi|no gelecek|gelir idi|no gel",
            "görmek|görecek|görecek mi|görecek mi|no görecek|görecek|no gör",
            "kalmak|kalacak|kalacak mı||no kalacak|kalır idi|no kal",
            "bilmek||||||no bil",
            "vermek||||||no ver",
            "satmak||||||",
        ];
        assert!(needs_laws(&o, &base.map(word), &shape(7)));
        let (ws, sh, rs) = run(&base, true);
        assert_eq!((rs.len(), sh.cells), (3, 7));
        assert!(ws[..4].iter().all(|w| !w.cells[5].is_empty()));
        assert!(ws[..6].iter().all(|w| !w.cells[6].is_empty()));
        for (wi, row) in base.iter().enumerate() {
            for (c, f) in row.split('|').enumerate().skip(2).take(3) {
                if let Some(r) = (!f.is_empty()).then(|| &rs[c - 2]) {
                    let h = &ws[wi].cells[usize::from(r.from[0])][0].letters;
                    chk(&rs, r.cell, h, true, Some(f));
                }
            }
        }
        chk(&rs, 3, "alacak", true, Some("alacak mı"));
        let (mut mis, mut fix) = (base, base);
        mis[2] = "görmek|görecek|görecek mı|görecek mi|no görecek|görecek|no gör";
        fix[0] = "almak|alacak|alacak mı|alacak mi|no alacak|alacak|no al";
        fix[2] = "görmek|görecek|görecek mi||no görecek|görecek|no gör";
        for (rows, l, c, h, w) in [
            (&base, false, 2, "alacak", None),
            (&base, false, 3, "gelecek", Some("gelecek mi")),
            (&mis, true, 2, "görecek", None),
            (&mis, true, 3, "görecek", Some("görecek mi")),
            (&fix, true, 2, "alacak", Some("alacak mı")),
            (&fix, true, 3, "alacak", Some("alacak mi")),
            (&fix, true, 3, "gelecek", Some("gelecek mi")),
        ] {
            let (ws, sh, rs) = run(rows, l);
            chk(&rs, c, h, l, w);
            assert!(w.is_some() || (sh.cells == 7 && !ws[0].cells[usize::from(c)].is_empty()));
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
            let rs = factor(&o, &mut ws, &mut shape(3), None);
            let rel = rs.iter().find(|r| r.cell == 2).expect("rel");
            let ret = &ws[19].cells[usize::from(rel.from[0])][0].letters;
            let got = rel.told(ret, 0.0, None).map(|x| x.0);
            assert_eq!(got, Some(format!("no {h}")));
        }
        let n = usize::from(u16::MAX) + 1;
        let mut ws = ["l0|no h0", "l1|no h1", "l2|", "l3|"].map(word);
        ws.iter_mut().for_each(|w| w.cells.resize(n, vec![]));
        let mut sh = shape(n);
        assert_eq!((factor(&o, &mut ws, &mut sh, None).len(), sh.cells), (0, n));
        assert_eq!(ws[0].cells[1][0].letters, "no h0");
    }

    #[test]
    fn tries_every_covering_harmony_class() {
        let o = ortho("aeıioöuü");
        for (b, g) in [('U', 'I'), ('I', 'U')] {
            let p = crate::laws::compile(&[harm(b, "aeo", "iıu"), harm(g, "aeo", "ıiü")]).unwrap();
            let cls = [(b, "iıu".chars().collect()), (g, "ıiü".chars().collect())];
            let mut ws = ["almak|alacak mı", "gelmek|gelecek mi", "bilmek|", "vermek|"].map(word);
            let rs = factor(&o, &mut ws, &mut shape(2), Some((&p, cls.as_slice())));
            assert_eq!(rs.len(), 1);
            let f = |h| rs[0].told(h, 0.0, Some(&p)).map(|x| x.0);
            assert_eq!(f("alacak").as_deref(), Some("alacak mı"));
            assert_eq!(f("gelecek").as_deref(), Some("gelecek mi"));
        }
    }
}
