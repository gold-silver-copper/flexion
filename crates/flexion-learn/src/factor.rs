//! Compositional feature-factored morphological realization: learns ordered
//! morpheme-slot tables (via Forward-Backward EM + allomorph clustering) and
//! stem-context × agreement-ending decompositions from `(lemma, feature_atoms,
//! form)` training rows. Every learned realizer compiles to deterministic,
//! human-readable lookup and edge-rule tables (zero opaque weights) and
//! generalizes zero-shot to unseen combinations across learned slots.

use crate::laws::{self, Change};
use sound_law::Program;
use std::collections::{BTreeMap, BTreeSet};
use unicode_normalization::UnicodeNormalization;

/// One training observation for a part of speech. Inputs (`lemma`, `form`)
/// are expected to be Unicode NFC-normalized.
#[derive(Debug, Clone)]
pub struct Sample<'a> {
    pub lemma: &'a str,
    pub atoms: Vec<String>,
    pub form: &'a str,
}

/// Minimal edit decomposing `src -> dst` around their longest common
/// contiguous substring (preferring rightmost match so prefixes do not eat
/// into stems).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Edit {
    pub pref_del: usize,
    pub pref_add: String,
    pub suf_del: usize,
    pub suf_add: String,
}

impl Edit {
    pub fn extract(src: &str, dst: &str) -> Edit {
        let sc: Vec<char> = src.chars().collect();
        let dc: Vec<char> = dst.chars().collect();
        let (m, n) = (sc.len(), dc.len());
        let (mut best_len, mut best_i, mut best_j) = (0usize, 0usize, 0usize);
        let mut prev = vec![0usize; n + 1];
        let mut curr = vec![0usize; n + 1];
        for (i, &a) in sc.iter().enumerate() {
            for (j, &b) in dc.iter().enumerate() {
                let v = if a == b {
                    prev.get(j).copied().unwrap_or(0) + 1
                } else {
                    0
                };
                if let Some(slot) = curr.get_mut(j + 1) {
                    *slot = v;
                }
                if v > best_len || (v == best_len && j + 1 >= best_j + best_len) {
                    best_len = v;
                    best_i = i + 1 - v;
                    best_j = j + 1 - v;
                }
            }
            std::mem::swap(&mut prev, &mut curr);
            curr.fill(0);
        }
        if best_len == 0 {
            return Edit {
                pref_del: m,
                pref_add: String::new(),
                suf_del: 0,
                suf_add: dst.to_string(),
            };
        }
        Edit {
            pref_del: best_i,
            pref_add: dc.iter().take(best_j).collect(),
            suf_del: m - (best_i + best_len),
            suf_add: dc.iter().skip(best_j + best_len).collect(),
        }
    }

    pub fn apply(&self, src: &str) -> Option<String> {
        let sc: Vec<char> = src.chars().collect();
        let keep = sc
            .len()
            .checked_sub(self.pref_del)?
            .checked_sub(self.suf_del)?;
        let mid: String = sc.iter().skip(self.pref_del).take(keep).collect();
        Some(nfc(&format!("{}{}{}", self.pref_add, mid, self.suf_add)))
    }
}

fn nfc(s: &str) -> String {
    s.nfc().collect()
}

/// Hierarchical longest-edge decision table (either suffixes of `#key` up to
/// length 9 or prefixes of `key#` up to length 7), following the Elsewhere
/// Principle: the longest supported, high-purity edge decides.
#[derive(Debug, Clone)]
struct EdgeRules<V> {
    rules: BTreeMap<String, (V, u64, u64)>,
    prefix: bool,
}

impl<V: Clone + Ord> EdgeRules<V> {
    fn learn_suffix(pairs: &[(&str, V)]) -> EdgeRules<V> {
        Self::learn(pairs, false)
    }

    fn learn_prefix(pairs: &[(&str, V)]) -> EdgeRules<V> {
        Self::learn(pairs, true)
    }

    fn learn(pairs: &[(&str, V)], prefix: bool) -> EdgeRules<V> {
        let max_k = if prefix { 7 } else { 9 };
        let mut counts: BTreeMap<String, BTreeMap<V, u64>> = BTreeMap::new();
        for (key, val) in pairs {
            let cs: Vec<char> = if prefix {
                key.chars().chain(std::iter::once('#')).collect()
            } else {
                std::iter::once('#').chain(key.chars()).collect()
            };
            let n = cs.len();
            for k in 0..=max_k.min(n) {
                let edge: String = if prefix {
                    cs.iter().take(k).collect()
                } else {
                    cs.iter().skip(n - k).collect()
                };
                *counts
                    .entry(edge)
                    .or_default()
                    .entry(val.clone())
                    .or_default() += 1;
            }
        }
        let mut rules = BTreeMap::new();
        for (edge, by_v) in counts {
            let total: u64 = by_v.values().copied().sum();
            if let Some((best_v, best_n)) = by_v
                .into_iter()
                .max_by(|(v1, c1), (v2, c2)| c1.cmp(c2).then_with(|| v2.cmp(v1)))
            {
                rules.insert(edge, (best_v, best_n, total));
            }
        }
        EdgeRules { rules, prefix }
    }

    fn predict(&self, key: &str) -> Option<&V> {
        let max_k = if self.prefix { 7 } else { 9 };
        let cs: Vec<char> = if self.prefix {
            key.chars().chain(std::iter::once('#')).collect()
        } else {
            std::iter::once('#').chain(key.chars()).collect()
        };
        let n = cs.len();
        let top = max_k.min(n);
        let slice_at = |k: usize| -> String {
            if self.prefix {
                cs.iter().take(k).collect()
            } else {
                cs.iter().skip(n - k).collect()
            }
        };
        // Exact full-key match (seen lemma in unseen cell).
        if n <= max_k
            && let Some((val, _, _)) = self.rules.get(&slice_at(n))
        {
            return Some(val);
        }
        // Pass 1: longest supported, high-purity edge (>= 2 rows, >= 70% pure).
        for k in (1..=top).rev() {
            if let Some((val, best, total)) = self.rules.get(&slice_at(k))
                && *total >= 2
                && best.saturating_mul(10) >= total.saturating_mul(7)
            {
                return Some(val);
            }
        }
        // Pass 2: longest supported short edge (>= 2 rows).
        for k in (1..=top.min(3)).rev() {
            if let Some((val, _, total)) = self.rules.get(&slice_at(k))
                && *total >= 2
            {
                return Some(val);
            }
        }
        self.rules.get("").map(|(v, _, _)| v)
    }
}

/// Automatically partition atomic feature tokens into mutually-exclusive
/// dimensions: `HEAD(...)` shares dimension `HEAD`, and remaining bare atoms
/// (excluding constant POS tags appearing in > 99% of rows) are grouped into
/// mutually-exclusive cliques by zero co-occurrence.
fn discover_dimensions(samples: &[Sample<'_>]) -> (BTreeMap<String, String>, Vec<String>) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut cooccur: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for s in samples {
        let uniq: BTreeSet<&str> = s.atoms.iter().map(String::as_str).collect();
        for &a in &uniq {
            *counts.entry(a.to_string()).or_default() += 1;
            let entry = cooccur.entry(a.to_string()).or_default();
            for &b in &uniq {
                if a != b {
                    entry.insert(b.to_string());
                }
            }
        }
    }
    let mut ordered: Vec<(String, usize)> = counts.into_iter().collect();
    ordered.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut dim_of: BTreeMap<String, String> = BTreeMap::new();
    let mut bare: Vec<String> = Vec::new();
    let threshold = samples.len().saturating_mul(99) / 100;
    for (tok, cnt) in ordered {
        if let Some((head, _)) = tok.split_once('(') {
            let head = head.to_string();
            dim_of.insert(tok, head);
        } else if cnt <= threshold {
            bare.push(tok);
        }
    }
    let mut cliques: Vec<Vec<String>> = Vec::new();
    for tok in bare {
        let mut placed = false;
        for c in &mut cliques {
            if c.iter()
                .all(|u| !cooccur.get(&tok).is_some_and(|s| s.contains(u)))
            {
                c.push(tok.clone());
                placed = true;
                break;
            }
        }
        if !placed {
            cliques.push(vec![tok]);
        }
    }
    for (idx, c) in cliques.into_iter().enumerate() {
        let label: Vec<&str> = c.iter().take(3).map(String::as_str).collect();
        let dname = format!("D{idx}({})", label.join("/"));
        for tok in c {
            dim_of.insert(tok, dname.clone());
        }
    }
    let dims: Vec<String> = dim_of
        .values()
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    (dim_of, dims)
}

/// Log-sum-exp of two log probabilities.
fn log_add(a: f64, b: f64) -> f64 {
    const NEG_INF: f64 = -1e30;
    if a <= NEG_INF / 2.0 {
        return b;
    }
    if b <= NEG_INF / 2.0 {
        return a;
    }
    if a >= b {
        a + (b - a).exp().ln_1p()
    } else {
        b + (a - b).exp().ln_1p()
    }
}

/// Exact Forward-Backward EM segmenting each string into `k` ordered slots,
/// where slot `s` emits a substring conditioned on value `vals[s]`.
/// Returns the MAP table `Vec<BTreeMap<String, String>>` and final log-likelihood.
fn em_segment(
    strings: &[String],
    val_tuples: &[Vec<String>],
    k_slots: usize,
    max_piece: usize,
    n_iters: usize,
) -> (Vec<BTreeMap<String, String>>, f64) {
    const NEG_INF: f64 = -1e30;
    const FLOOR_LOGP: f64 = -20.723_265_8; // ln(1e-9)
    let char_vecs: Vec<Vec<char>> = strings.iter().map(|s| s.chars().collect()).collect();

    // Initialize P_k(substr | val) over reachable positions (slot 0 emits
    // prefixes, last slot emits suffixes) by per-string document frequency,
    // counting each substring at most once per string so empty substrings
    // are not multiplied by string length in interior slots.
    let mut probs: Vec<BTreeMap<String, BTreeMap<String, f64>>> = vec![BTreeMap::new(); k_slots];
    for (cs, vt) in char_vecs.iter().zip(val_tuples) {
        let l = cs.len();
        for (k, val) in vt.iter().enumerate().take(k_slots) {
            if let Some(pk) = probs.get_mut(k) {
                let dv = pk.entry(val.clone()).or_default();
                let mut seen: BTreeSet<String> = BTreeSet::new();
                let a_range = if k == 0 { 0..=0 } else { 0..=l };
                for a in a_range {
                    let end = l.min(a + max_piece);
                    if k + 1 == k_slots {
                        if l <= end {
                            let sub: String = cs.iter().skip(a).take(l - a).collect();
                            seen.insert(sub);
                        }
                    } else {
                        for b in a..=end {
                            let sub: String = cs.iter().skip(a).take(b - a).collect();
                            seen.insert(sub);
                        }
                    }
                }
                for sub in seen {
                    let w = if sub.is_empty() {
                        0.5
                    } else {
                        (-0.10 * sub.chars().count() as f64).exp()
                    };
                    *dv.entry(sub).or_default() += w;
                }
            }
        }
    }
    for pk in &mut probs {
        for dv in pk.values_mut() {
            let z: f64 = dv.values().sum();
            if z > 0.0 {
                for p in dv.values_mut() {
                    *p = (*p / z).ln();
                }
            }
        }
    }

    let mut last_counts: Vec<BTreeMap<String, BTreeMap<String, f64>>> =
        vec![BTreeMap::new(); k_slots];
    let mut total_ll = NEG_INF;

    for _ in 0..n_iters {
        let mut counts: Vec<BTreeMap<String, BTreeMap<String, f64>>> =
            vec![BTreeMap::new(); k_slots];
        let mut iter_ll = 0.0;
        let mut scored_rows = 0usize;

        for (cs, vt) in char_vecs.iter().zip(val_tuples) {
            let l = cs.len();
            let mut alpha = vec![vec![NEG_INF; l + 1]; k_slots + 1];
            if let Some(a0) = alpha.first_mut().and_then(|r| r.first_mut()) {
                *a0 = 0.0;
            }
            for k in 0..k_slots {
                let Some(val) = vt.get(k) else { continue };
                let pk = probs.get(k).and_then(|m| m.get(val));
                for i in 0..=l {
                    let ai = alpha
                        .get(k)
                        .and_then(|r| r.get(i))
                        .copied()
                        .unwrap_or(NEG_INF);
                    if ai <= NEG_INF / 2.0 {
                        continue;
                    }
                    let end = l.min(i + max_piece);
                    let mut sub = String::with_capacity(end - i);
                    for j in i..=end {
                        if j > i
                            && let Some(&ch) = cs.get(j - 1)
                        {
                            sub.push(ch);
                        }
                        let lp = pk.and_then(|m| m.get(&sub)).copied().unwrap_or(FLOOR_LOGP);
                        if let Some(slot) = alpha.get_mut(k + 1).and_then(|r| r.get_mut(j)) {
                            *slot = log_add(*slot, ai + lp);
                        }
                    }
                }
            }
            let ll = alpha
                .get(k_slots)
                .and_then(|r| r.get(l))
                .copied()
                .unwrap_or(NEG_INF);
            // Because unseen substrings take finite FLOOR_LOGP, reachability
            // depends only on `l <= k_slots * max_piece`, so every slot order
            // scores the exact same subset of rows.
            if ll <= NEG_INF / 2.0 {
                continue;
            }
            iter_ll += ll;
            scored_rows += 1;
            let mut beta = vec![vec![NEG_INF; l + 1]; k_slots + 1];
            if let Some(bl) = beta.get_mut(k_slots).and_then(|r| r.get_mut(l)) {
                *bl = 0.0;
            }
            for k in (0..k_slots).rev() {
                let Some(val) = vt.get(k) else { continue };
                let pk = probs.get(k).and_then(|m| m.get(val));
                for i in 0..=l {
                    let mut acc = NEG_INF;
                    let end = l.min(i + max_piece);
                    let mut sub = String::with_capacity(end - i);
                    for j in i..=end {
                        if j > i
                            && let Some(&ch) = cs.get(j - 1)
                        {
                            sub.push(ch);
                        }
                        let bj = beta
                            .get(k + 1)
                            .and_then(|r| r.get(j))
                            .copied()
                            .unwrap_or(NEG_INF);
                        if bj <= NEG_INF / 2.0 {
                            continue;
                        }
                        let lp = pk.and_then(|m| m.get(&sub)).copied().unwrap_or(FLOOR_LOGP);
                        acc = log_add(acc, lp + bj);
                    }
                    if let Some(slot) = beta.get_mut(k).and_then(|r| r.get_mut(i)) {
                        *slot = acc;
                    }
                }
            }
            for k in 0..k_slots {
                let Some(val) = vt.get(k) else { continue };
                let pk = probs.get(k).and_then(|m| m.get(val));
                let Some(ck_map) = counts.get_mut(k) else {
                    continue;
                };
                let ck = ck_map.entry(val.clone()).or_default();
                for i in 0..=l {
                    let ai = alpha
                        .get(k)
                        .and_then(|r| r.get(i))
                        .copied()
                        .unwrap_or(NEG_INF);
                    if ai <= NEG_INF / 2.0 {
                        continue;
                    }
                    let end = l.min(i + max_piece);
                    let mut sub = String::with_capacity(end - i);
                    for j in i..=end {
                        if j > i
                            && let Some(&ch) = cs.get(j - 1)
                        {
                            sub.push(ch);
                        }
                        let bj = beta
                            .get(k + 1)
                            .and_then(|r| r.get(j))
                            .copied()
                            .unwrap_or(NEG_INF);
                        if bj <= NEG_INF / 2.0 {
                            continue;
                        }
                        let lp = pk.and_then(|m| m.get(&sub)).copied().unwrap_or(FLOOR_LOGP);
                        let post = (ai + lp + bj - ll).exp();
                        if post > 1e-6 {
                            *ck.entry(sub.clone()).or_default() += post;
                        }
                    }
                }
            }
        }
        total_ll = if scored_rows > 0 { iter_ll } else { NEG_INF };
        // M-step
        probs = vec![BTreeMap::new(); k_slots];
        for (k, ck_map) in counts.iter().enumerate() {
            if let Some(pk) = probs.get_mut(k) {
                for (val, sub_counts) in ck_map {
                    let z: f64 = sub_counts.values().sum::<f64>() + 1e-6;
                    let entry = pk.entry(val.clone()).or_default();
                    for (sub, &c) in sub_counts {
                        entry.insert(sub.clone(), ((c + 1e-7) / z).ln());
                    }
                }
            }
        }
        last_counts = counts;
    }

    let best_map = last_counts
        .into_iter()
        .map(|ck_map| {
            ck_map
                .into_iter()
                .filter_map(|(val, sub_counts)| {
                    let best = sub_counts
                        .into_iter()
                        .max_by(|(s1, c1), (s2, c2)| c1.total_cmp(c2).then_with(|| s2.cmp(s1)))?
                        .0;
                    Some((val, best))
                })
                .collect()
        })
        .collect();
    (best_map, total_ll)
}

/// Suffix edit `(pref_del, suf_del, suf_add)` applied to a main word after prefix slots.
type SuffixEdit = (usize, usize, String);

/// Cluster TAMs whose primary-dim leading prefixes agree on >= 80% of shared values.
fn cluster_tams(
    tam_pref: BTreeMap<String, BTreeMap<String, BTreeMap<String, usize>>>,
) -> BTreeMap<String, usize> {
    let tam_mode: BTreeMap<String, BTreeMap<String, String>> = tam_pref
        .into_iter()
        .map(|(t, by_d0)| {
            let m = by_d0
                .into_iter()
                .filter_map(|(d0, lc)| {
                    let best = lc
                        .into_iter()
                        .max_by(|(s1, c1), (s2, c2)| c1.cmp(c2).then_with(|| s2.cmp(s1)))?
                        .0;
                    Some((d0, best))
                })
                .collect();
            (t, m)
        })
        .collect();
    let mut tams_sorted: Vec<&String> = tam_mode.keys().collect();
    tams_sorted.sort_by(|a, b| {
        let la = tam_mode.get(*a).map_or(0, BTreeMap::len);
        let lb = tam_mode.get(*b).map_or(0, BTreeMap::len);
        lb.cmp(&la).then_with(|| a.cmp(b))
    });
    let mut clusters: Vec<(BTreeMap<String, String>, Vec<String>)> = Vec::new();
    for tam in tams_sorted {
        let Some(m) = tam_mode.get(tam) else { continue };
        let mut best_c: Option<(f64, usize)> = None;
        for (ci, (rep, _)) in clusters.iter().enumerate() {
            let (mut shared, mut agree) = (0usize, 0usize);
            for (d0, lead) in m {
                if let Some(rl) = rep.get(d0) {
                    shared += 1;
                    if rl == lead {
                        agree += 1;
                    }
                }
            }
            if shared > 0 {
                let rate = agree as f64 / shared as f64;
                if rate >= 0.80 && best_c.is_none_or(|(br, _)| rate > br) {
                    best_c = Some((rate, ci));
                }
            }
        }
        if let Some((_, ci)) = best_c
            && let Some((rep, ts)) = clusters.get_mut(ci)
        {
            ts.push(tam.clone());
            for (d0, lead) in m {
                rep.entry(d0.clone()).or_insert_with(|| lead.clone());
            }
        } else {
            clusters.push((m.clone(), vec![tam.clone()]));
        }
    }
    let mut tam_to_cls: BTreeMap<String, usize> = BTreeMap::new();
    for (ci, (_, ts)) in clusters.into_iter().enumerate() {
        for t in ts {
            tam_to_cls.insert(t, ci);
        }
    }
    tam_to_cls
}

/// Agglutinative word-wise prefix/auxiliary slot realizer learned via EM.
#[derive(Debug, Clone)]
pub struct PrefixSlots {
    known_atoms: BTreeSet<String>,
    dim_of: BTreeMap<String, String>,
    small_dims: Vec<String>,
    primary_dim: String,
    secondary_dim: String,
    tam_word_count: BTreeMap<String, usize>,
    tam_fixed_aux: BTreeMap<String, String>,
    tam_to_cls: BTreeMap<String, usize>,
    main_tam_to_cls: BTreeMap<String, usize>,
    aux_slots: Vec<BTreeMap<String, String>>,
    main_slots: Vec<BTreeMap<String, String>>,
    main_order: [usize; 3],
    suffix_by_tam: BTreeMap<String, EdgeRules<SuffixEdit>>,
    default_suffix: SuffixEdit,
}

impl PrefixSlots {
    pub fn learn(samples: &[Sample<'_>]) -> Option<PrefixSlots> {
        if samples.len() < 100 {
            return None;
        }
        // Only handle 1-word and 2-word (auxiliary + main) forms.
        if samples.iter().any(|s| s.form.split(' ').count() > 2) {
            return None;
        }
        let known_atoms: BTreeSet<String> = samples
            .iter()
            .flat_map(|s| s.atoms.iter().cloned())
            .collect();
        let (dim_of, dims) = discover_dimensions(samples);
        let mut dim_vals: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (tok, d) in &dim_of {
            dim_vals.entry(d.clone()).or_default().insert(tok.clone());
        }
        let mut big_dims: Vec<(usize, String)> = dim_vals
            .iter()
            .filter(|(_, vs)| vs.len() >= 7)
            .map(|(d, vs)| (vs.len(), d.clone()))
            .collect();
        big_dims.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        if big_dims.len() < 2 {
            return None;
        }
        // Only engage for prefix-rich agglutinative paradigms.
        let mut pref_nonempty = 0usize;
        let mut distinct_prefs: BTreeSet<String> = BTreeSet::new();
        for s in samples {
            let main_w = s.form.rsplit(' ').next().unwrap_or(s.form);
            let e = Edit::extract(s.lemma, main_w);
            if !e.pref_add.is_empty() {
                pref_nonempty += 1;
                distinct_prefs.insert(e.pref_add);
            }
        }
        if pref_nonempty * 2 < samples.len() || distinct_prefs.len() < 50 {
            return None;
        }

        // Order the two high-cardinality dimensions by which correlates more strongly
        // with the word's leading 2 characters (subject/outer agreement first).
        let (d_a, d_b) = (big_dims.first()?.1.clone(), big_dims.get(1)?.1.clone());
        let lead_purity = |dim: &str| -> f64 {
            let mut by_v: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
            for s in samples {
                let v = s
                    .atoms
                    .iter()
                    .find(|a| dim_of.get(*a).is_some_and(|d| d == dim))
                    .cloned()
                    .unwrap_or_else(|| "NONE".into());
                let lead: String = s.form.chars().take(2).collect();
                *by_v.entry(v).or_default().entry(lead).or_default() += 1;
            }
            let (mut hits, mut tot) = (0usize, 0usize);
            for m in by_v.values() {
                let s: usize = m.values().sum();
                let best = m.values().copied().max().unwrap_or(0);
                hits += best;
                tot += s;
            }
            hits as f64 / tot.max(1) as f64
        };
        let (primary_dim, secondary_dim) = if lead_purity(&d_a) >= lead_purity(&d_b) {
            (d_a, d_b)
        } else {
            (d_b, d_a)
        };
        let small_dims: Vec<String> = dims
            .iter()
            .filter(|d| *d != &primary_dim && *d != &secondary_dim)
            .cloned()
            .collect();

        let extract_triple = |atoms: &[String]| -> (String, String, String) {
            let mut vals: BTreeMap<&str, &str> = BTreeMap::new();
            for a in atoms {
                if let Some(d) = dim_of.get(a) {
                    vals.insert(d.as_str(), a.as_str());
                }
            }
            let tam: Vec<&str> = small_dims
                .iter()
                .map(|d| vals.get(d.as_str()).copied().unwrap_or("NONE"))
                .collect();
            (
                tam.join(";"),
                vals.get(primary_dim.as_str())
                    .copied()
                    .unwrap_or("NONE")
                    .to_string(),
                vals.get(secondary_dim.as_str())
                    .copied()
                    .unwrap_or("NONE")
                    .to_string(),
            )
        };

        // Record word count per TAM, detect invariant auxiliary words, and cluster
        // TAMs by primary-dim leading prefix allomorphy (separately for first word
        // and for 2-word main word).
        let mut wc_counts: BTreeMap<String, BTreeMap<usize, usize>> = BTreeMap::new();
        let mut aux_word_counts: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        let mut tam_pref: BTreeMap<String, BTreeMap<String, BTreeMap<String, usize>>> =
            BTreeMap::new();
        let mut main_tam_pref: BTreeMap<String, BTreeMap<String, BTreeMap<String, usize>>> =
            BTreeMap::new();
        let mut parsed = Vec::with_capacity(samples.len());
        for s in samples {
            let (tam, d0, d1) = extract_triple(&s.atoms);
            let words: Vec<&str> = s.form.split(' ').collect();
            *wc_counts
                .entry(tam.clone())
                .or_default()
                .entry(words.len())
                .or_default() += 1;
            let p_str = if words.len() == 1 {
                Edit::extract(s.lemma, words.first().copied().unwrap_or("")).pref_add
            } else {
                let aw = words.first().copied().unwrap_or("");
                *aux_word_counts
                    .entry(tam.clone())
                    .or_default()
                    .entry(aw.to_string())
                    .or_default() += 1;
                let mw_pref = Edit::extract(s.lemma, words.get(1).copied().unwrap_or("")).pref_add;
                let mlead: String = mw_pref.chars().take(1).collect();
                if !mlead.is_empty() {
                    *main_tam_pref
                        .entry(tam.clone())
                        .or_default()
                        .entry(d0.clone())
                        .or_default()
                        .entry(mlead)
                        .or_default() += 1;
                }
                aw.to_string()
            };
            let lead: String = p_str.chars().take(1).collect();
            if !lead.is_empty() {
                *tam_pref
                    .entry(tam.clone())
                    .or_default()
                    .entry(d0.clone())
                    .or_default()
                    .entry(lead)
                    .or_default() += 1;
            }
            parsed.push((s.lemma, words, tam, d0, d1));
        }
        let tam_word_count: BTreeMap<String, usize> = wc_counts
            .into_iter()
            .filter_map(|(t, m)| {
                let best = m
                    .into_iter()
                    .max_by(|(w1, c1), (w2, c2)| c1.cmp(c2).then_with(|| w2.cmp(w1)))?
                    .0;
                Some((t, best))
            })
            .collect();
        let tam_fixed_aux: BTreeMap<String, String> = aux_word_counts
            .into_iter()
            .filter_map(|(t, m)| {
                let tot: usize = m.values().sum();
                let (best_w, best_c) = m
                    .into_iter()
                    .max_by(|(w1, c1), (w2, c2)| c1.cmp(c2).then_with(|| w2.cmp(w1)))?;
                (tot >= 3 && best_c * 20 >= tot * 19).then_some((t, best_w))
            })
            .collect();

        let tam_to_cls = cluster_tams(tam_pref);
        let main_tam_to_cls = cluster_tams(main_tam_pref);

        // Prepare word-wise EM datasets + suffix rules per TAM.
        let mut aux_strs = Vec::new();
        let mut aux_vts = Vec::new();
        let mut main_strs = Vec::new();
        let mut main_vts = Vec::new();
        let mut suf_pairs_by_tam: BTreeMap<String, Vec<(&str, SuffixEdit)>> = BTreeMap::new();
        let mut suf_global: BTreeMap<SuffixEdit, usize> = BTreeMap::new();

        for (lemma, words, tam, d0, d1) in &parsed {
            let cls = tam_to_cls.get(tam).copied().unwrap_or(0);
            let main_w = if words.len() == 2 {
                if !tam_fixed_aux.contains_key(tam) {
                    aux_strs.push(words.first().copied().unwrap_or("").to_string());
                    aux_vts.push(vec![format!("{cls}|{d0}"), tam.clone()]);
                }
                let mcls = main_tam_to_cls.get(tam).copied().unwrap_or(0);
                main_vts.push(vec![
                    format!("W1:{mcls}|{d0}"),
                    format!("W1|{tam}"),
                    d1.clone(),
                ]);
                words.get(1).copied().unwrap_or("")
            } else {
                main_vts.push(vec![
                    format!("W0:{cls}|{d0}"),
                    format!("W0|{tam}"),
                    d1.clone(),
                ]);
                words.first().copied().unwrap_or("")
            };
            let e = Edit::extract(lemma, main_w);
            main_strs.push(e.pref_add);
            let se = (e.pref_del, e.suf_del, e.suf_add);
            *suf_global.entry(se.clone()).or_default() += 1;
            suf_pairs_by_tam
                .entry(tam.clone())
                .or_default()
                .push((*lemma, se));
        }

        let aux_max_piece = aux_strs
            .iter()
            .map(|s| s.chars().count())
            .max()
            .unwrap_or(10)
            .clamp(10, 24);
        let aux_slots = if aux_strs.is_empty() {
            Vec::new()
        } else {
            em_segment(&aux_strs, &aux_vts, 2, aux_max_piece, 15).0
        };

        let main_max_piece = main_strs
            .iter()
            .map(|s| s.chars().count())
            .max()
            .unwrap_or(10)
            .clamp(10, 20);

        // Pick best permutation of the 3 main slots by EM log-likelihood on a
        // deterministic subsample (strided when >= 4,000 rows), then refit on all rows.
        let perms: [[usize; 3]; 6] = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        let step = (main_strs.len() / 2000).max(1);
        let sub_s: Vec<String> = main_strs.iter().step_by(step).cloned().collect();
        let sub_v: Vec<&Vec<String>> = main_vts.iter().step_by(step).collect();
        let mut best_order = [0, 1, 2];
        let mut best_ll = f64::NEG_INFINITY;
        for perm in perms {
            let p_vt: Vec<Vec<String>> = sub_v
                .iter()
                .map(|vt| {
                    perm.iter()
                        .map(|&i| vt.get(i).cloned().unwrap_or_default())
                        .collect()
                })
                .collect();
            let (_, ll) = em_segment(&sub_s, &p_vt, 3, main_max_piece, 6);
            if ll > best_ll {
                best_ll = ll;
                best_order = perm;
            }
        }
        let full_vt: Vec<Vec<String>> = main_vts
            .iter()
            .map(|vt| {
                best_order
                    .iter()
                    .map(|&i| vt.get(i).cloned().unwrap_or_default())
                    .collect()
            })
            .collect();
        let (main_slots, _) = em_segment(&main_strs, &full_vt, 3, main_max_piece, 15);

        let suffix_by_tam = suf_pairs_by_tam
            .into_iter()
            .map(|(t, ps)| (t, EdgeRules::learn_suffix(&ps)))
            .collect();
        let default_suffix = suf_global
            .into_iter()
            .max_by(|(e1, c1), (e2, c2)| c1.cmp(c2).then_with(|| e2.cmp(e1)))
            .map(|(e, _)| e)
            .unwrap_or((0, 0, String::new()));

        Some(PrefixSlots {
            known_atoms,
            dim_of,
            small_dims,
            primary_dim,
            secondary_dim,
            tam_word_count,
            tam_fixed_aux,
            tam_to_cls,
            main_tam_to_cls,
            aux_slots,
            main_slots,
            main_order: best_order,
            suffix_by_tam,
            default_suffix,
        })
    }

    pub fn predict(&self, lemma: &str, atoms: &[String]) -> Option<String> {
        // Reject unseen feature atoms rather than silently collapsing them
        // into an unmarked `"NONE"` slot value.
        if atoms.iter().any(|a| !self.known_atoms.contains(a)) {
            return None;
        }
        let mut vals: BTreeMap<&str, &str> = BTreeMap::new();
        for a in atoms {
            if let Some(d) = self.dim_of.get(a) {
                vals.insert(d.as_str(), a.as_str());
            }
        }
        let tam: String = self
            .small_dims
            .iter()
            .map(|d| vals.get(d.as_str()).copied().unwrap_or("NONE"))
            .collect::<Vec<_>>()
            .join(";");
        let &nwords = self.tam_word_count.get(&tam)?;
        let d0 = vals
            .get(self.primary_dim.as_str())
            .copied()
            .unwrap_or("NONE");
        let d1 = vals
            .get(self.secondary_dim.as_str())
            .copied()
            .unwrap_or("NONE");
        let cls = self.tam_to_cls.get(&tam).copied().unwrap_or(0);
        let mcls = self.main_tam_to_cls.get(&tam).copied().unwrap_or(0);

        let (pdel, sdel, sadd) = self
            .suffix_by_tam
            .get(&tam)
            .and_then(|r| r.predict(lemma))
            .unwrap_or(&self.default_suffix);
        let lc: Vec<char> = lemma.chars().collect();
        let keep = lc.len().checked_sub(*pdel)?.checked_sub(*sdel)?;
        let mid: String = lc.iter().skip(*pdel).take(keep).collect();

        let keys = if nwords == 2 {
            [
                format!("W1:{mcls}|{d0}"),
                format!("W1|{tam}"),
                d1.to_string(),
            ]
        } else {
            [
                format!("W0:{cls}|{d0}"),
                format!("W0|{tam}"),
                d1.to_string(),
            ]
        };
        let mut pref = String::new();
        for (slot_i, &orig_i) in self.main_order.iter().enumerate() {
            let k = keys.get(orig_i)?;
            let piece = self.main_slots.get(slot_i)?.get(k)?;
            pref.push_str(piece);
        }
        let main_w = format!("{pref}{mid}{sadd}");
        if nwords == 2 {
            if let Some(fixed) = self.tam_fixed_aux.get(&tam) {
                return Some(nfc(&format!("{fixed} {main_w}")));
            }
            let a0 = self.aux_slots.first()?.get(&format!("{cls}|{d0}"))?;
            let a1 = self.aux_slots.get(1)?.get(&tam)?;
            Some(nfc(&format!("{a0}{a1} {main_w}")))
        } else {
            Some(nfc(&main_w))
        }
    }

    pub fn summary(&self) -> String {
        let aux_n: usize = self.aux_slots.iter().map(BTreeMap::len).sum();
        let main_n: usize = self.main_slots.iter().map(BTreeMap::len).sum();
        format!(
            "PrefixSlots({}×{}, order={:?}, aux={aux_n}, main={main_n})",
            self.primary_dim, self.secondary_dim, self.main_order
        )
    }
}

/// Longest common prefix of a non-empty slice of strings (in Unicode scalars).
fn lcp(strs: &[&str]) -> String {
    let Some((&first, rest)) = strs.split_first() else {
        return String::new();
    };
    let mut pref: Vec<char> = first.chars().collect();
    for s in rest {
        let mut k = 0usize;
        for (a, b) in pref.iter().zip(s.chars()) {
            if *a == b {
                k += 1;
            } else {
                break;
            }
        }
        pref.truncate(k);
    }
    pref.into_iter().collect()
}

/// Single-edge edit `(del, add)` applied at either the prefix or suffix of a lemma.
type EdgeEdit = (usize, String);

/// Split `atoms` into `(stem_ctx, agreement_val)` along `end_dim(...)`.
/// Returns `None` if more than one atom has head `end_dim`, avoiding silent
/// discarding of repeated agreement heads.
fn split_stem_ctx(end_dim: &str, atoms: &[String]) -> Option<(String, String)> {
    let prefix_tag = format!("{end_dim}(");
    let mut ev: Option<String> = None;
    let mut rem: Vec<&str> = Vec::new();
    for a in atoms {
        if a.starts_with(&prefix_tag) {
            if ev.is_some() {
                return None;
            }
            ev = Some(a.clone());
        } else {
            rem.push(a.as_str());
        }
    }
    rem.sort_unstable();
    Some((rem.join(";"), ev.unwrap_or_else(|| "NONE".to_string())))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Ending {
    /// Ending eligible for a seam/tier post-concatenation program (`set_laws`).
    Apply(String),
    /// Harmony template built during `decompose_stems_with_harmony`: expands
    /// only the ending after the boundary while preserving `stem` verbatim,
    /// and declines if a reserved mark blocks expansion.
    Template(String),
    /// Literal surface ending that bypasses the ending program on combine.
    Literal(String),
}

/// Expand a harmony template after `stem`, keeping `stem` verbatim even during
/// iterative rules, and returning `None` if a reserved pattern mark blocks safe
/// expansion.
fn expand_harmony_ending(stem: &str, ending: &str, harmony: &[Change]) -> Option<String> {
    if stem
        .chars()
        .chain(ending.chars())
        .any(flexion::pattern::is_mark)
    {
        return None;
    }
    let mut realized: Vec<char> = ending.chars().collect();
    for change in harmony {
        let Change::Harmony {
            tier,
            map,
            adjacent,
        } = change
        else {
            continue;
        };
        for i in 0..realized.len() {
            let Some(&ch) = realized.get(i) else {
                continue;
            };
            if !map.iter().any(|&(c, _, _)| c == ch) {
                continue;
            }
            let trigger = if *adjacent {
                realized
                    .get(..i)
                    .and_then(|p| p.last().copied())
                    .or_else(|| stem.chars().next_back())
                    .filter(|c| tier.contains(c))
            } else {
                realized
                    .get(..i)
                    .and_then(|p| p.iter().rev().find(|c| tier.contains(c)).copied())
                    .or_else(|| stem.chars().rev().find(|c| tier.contains(c)))
            };
            if let Some(&(_, _, value)) = map.iter().find(|&&(c, t, _)| c == ch && t == trigger)
                && let Some(slot) = realized.get_mut(i)
            {
                *slot = value;
            }
        }
    }
    let mut out = String::with_capacity(stem.len() + ending.len());
    out.push_str(stem);
    out.extend(realized);
    Some(out)
}

/// Agreement-ending decision tables conditioned on `(stem_ctx, agreement_val)`
/// with zero-shot backoff to `agreement_val` alone.
#[derive(Debug, Clone)]
pub struct EndingTable {
    end_dim: String,
    harmony: Vec<Change>,
    program: Option<Program<'static>>,
    end_rules_ctx: BTreeMap<(String, String), EdgeRules<Ending>>,
    end_rules_ev: BTreeMap<String, EdgeRules<Ending>>,
}

impl EndingTable {
    /// Split `atoms` into `(stem_ctx, agreement_val)`, returning `None` if
    /// multiple atoms share the agreement head.
    pub fn split(&self, atoms: &[String]) -> Option<(String, String)> {
        split_stem_ctx(&self.end_dim, atoms)
    }

    /// Combine a predicted `stem` with the agreement ending for `(ctx, ev)`.
    pub fn combine(&self, ctx: &str, ev: &str, stem: &str) -> Option<String> {
        let ending = self.ending(ctx, ev, stem)?;
        let built = match ending {
            Ending::Apply(suf) => flexion::join_stem_ending(stem, suf, self.program.as_ref()),
            Ending::Template(suf) => expand_harmony_ending(stem, suf, &self.harmony)?,
            Ending::Literal(suf) => format!("{stem}{suf}"),
        };
        Some(nfc(&built))
    }

    fn ending(&self, ctx: &str, ev: &str, stem: &str) -> Option<&Ending> {
        self.end_rules_ctx
            .get(&(ctx.to_string(), ev.to_string()))
            .and_then(|r| r.predict(stem))
            .or_else(|| {
                (ev != "NONE")
                    .then(|| self.end_rules_ev.get(ev).and_then(|r| r.predict(stem)))
                    .flatten()
            })
    }

    /// Replace the seam/tier ending program with rules run in the given order.
    /// Declines (`false`) on a harmony-template table so its template expander
    /// cannot be detached.
    pub fn set_laws(&mut self, changes: &[Change]) -> bool {
        if !self.harmony.is_empty() {
            return false;
        }
        let Some(program) = laws::compile(changes) else {
            return false;
        };
        self.program = Some(program);
        true
    }

    pub fn end_dim(&self) -> &str {
        &self.end_dim
    }

    pub fn end_tables_len(&self) -> usize {
        self.end_rules_ctx.len()
    }
}

/// Replace a modal literal only where a learned class predicts more of
/// the aligned ending observations. The prefix is the observed surface so
/// a later suffix vowel can read an earlier one.
fn harmonic_template(
    modal: &str,
    observations: &[(&str, &str)],
    classes: &BTreeMap<char, BTreeSet<char>>,
    harmony: &[Change],
) -> String {
    let len = modal.chars().count();
    modal
        .chars()
        .enumerate()
        .map(|(i, literal)| {
            let mut gains = BTreeMap::<char, i32>::new();
            for &(form, suffix) in observations {
                if suffix.chars().count() != len
                    || !modal.chars().zip(suffix.chars()).all(|(a, b)| {
                        a == b
                            || classes
                                .values()
                                .any(|vs| vs.contains(&a) && vs.contains(&b))
                    })
                {
                    continue;
                }
                let Some((at, gold)) = suffix.char_indices().nth(i) else {
                    continue;
                };
                let Some(prefix_end) = form
                    .len()
                    .checked_sub(suffix.len())
                    .and_then(|n| n.checked_add(at))
                else {
                    continue;
                };
                let Some(before) = form.get(..prefix_end) else {
                    continue;
                };
                for (&class, values) in classes {
                    if values.contains(&literal) {
                        let ok = expand_harmony_ending(before, &class.to_string(), harmony)
                            .and_then(|built| {
                                built
                                    .strip_prefix(before)
                                    .map(|s| s.starts_with(gold) && s.chars().count() == 1)
                            })
                            .unwrap_or(false);
                        *gains.entry(class).or_default() +=
                            i32::from(ok) - i32::from(gold == literal);
                    }
                }
            }
            gains
                .into_iter()
                .filter(|&(_, gain)| gain >= 2)
                .max_by_key(|&(class, gain)| (gain, std::cmp::Reverse(class)))
                .map_or(literal, |(class, _)| class)
        })
        .collect()
}

fn strip_ending<'a>(form: &'a str, ending: &str, harmony: &[Change]) -> Option<&'a str> {
    if harmony.is_empty() {
        return form.strip_suffix(ending);
    }
    // Harmony replaces scalars one for one. Always verify the forward
    // round-trip so a surface literal colliding with a class symbol cannot
    // bypass the active harmony expander.
    let stem = if ending.is_empty() {
        form
    } else {
        let (at, _) = form
            .char_indices()
            .rev()
            .nth(ending.chars().count().checked_sub(1)?)?;
        form.get(..at)?
    };
    let built = expand_harmony_ending(stem, ending, harmony)?;
    (nfc(&built) == form).then_some(stem)
}

/// Extracted `(lemma, stem_ctx, stem)` training rows and learned agreement
/// endings from a 2-pass modal-ending decomposition.
#[derive(Debug, Clone)]
pub struct StemDecomposition {
    pub stem_rows: Vec<(String, String, String)>,
    pub endings: EndingTable,
}

/// Decompose single-word `samples` into dense `(lemma, stem_ctx, stem)` rows
/// and an [`EndingTable`] along the highest-cardinality `HEAD(...)` agreement
/// dimension. Multi-word analytic forms (containing spaces) are excluded
/// before dimension discovery. Can feed either [`StemEnding`] or a full
/// [`flexion::Grammar`] learned over the dense stem contexts.
pub fn decompose_stems(samples: &[Sample<'_>]) -> Option<StemDecomposition> {
    decompose_stems_with_harmony(samples, &[])
}

/// Bootstrap ending templates using target-POS harmony laws. Non-harmony
/// changes are ignored; a template is stripped only if reapplying it builds
/// the observed word.
pub fn decompose_stems_with_harmony(
    samples: &[Sample<'_>],
    harmony: &[Change],
) -> Option<StemDecomposition> {
    let harmony_only: Vec<Change> = harmony
        .iter()
        .filter(|c| matches!(c, Change::Harmony { .. }))
        .cloned()
        .collect();
    let classes: BTreeMap<char, BTreeSet<char>> = harmony_only
        .iter()
        .filter_map(|c| {
            if let Change::Harmony { map, .. } = c {
                Some(map)
            } else {
                None
            }
        })
        .flatten()
        .fold(BTreeMap::new(), |mut classes, &(class, _, value)| {
            classes
                .entry(class)
                .or_insert_with(BTreeSet::new)
                .insert(value);
            classes
        });
    // Filter out multi-word analytic forms before size check and dimension
    // discovery so excluded rows can never skew `end_dim` selection.
    let single: Vec<&Sample<'_>> = samples.iter().filter(|s| !s.form.contains(' ')).collect();
    if single.len() < 100 {
        return None;
    }
    // Find the highest-cardinality `HEAD(...)` dimension covering >= 50% of
    // single-word rows with >= 4 distinct values.
    let mut head_vals: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut head_cov: BTreeMap<String, usize> = BTreeMap::new();
    for s in &single {
        let mut seen_h: BTreeSet<&str> = BTreeSet::new();
        for a in &s.atoms {
            if let Some((h, _)) = a.split_once('(') {
                head_vals
                    .entry(h.to_string())
                    .or_default()
                    .insert(a.clone());
                if seen_h.insert(h) {
                    *head_cov.entry(h.to_string()).or_default() += 1;
                }
            }
        }
    }
    let end_dim = head_vals
        .into_iter()
        .filter_map(|(h, vs)| {
            let cov = head_cov.get(&h).copied().unwrap_or(0);
            (vs.len() >= 4 && cov.saturating_mul(2) >= single.len()).then_some((vs.len(), cov, h))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(b.2.cmp(&a.2)))?
        .2;

    let mut by_lc: BTreeMap<(&str, String), Vec<(String, &str)>> = BTreeMap::new();
    for s in &single {
        let Some((ctx, ev)) = split_stem_ctx(&end_dim, &s.atoms) else {
            continue;
        };
        by_lc.entry((s.lemma, ctx)).or_default().push((ev, s.form));
    }

    // Pass 1: bootstrap modal endings per `(ctx, ev)` from multi-form LCPs.
    let mut raw_end_cnt: BTreeMap<(String, String), BTreeMap<String, usize>> = BTreeMap::new();
    let mut observations = BTreeMap::<_, Vec<_>>::new();
    for ((_, ctx), ev_fs) in &by_lc {
        if ev_fs.len() >= 2 {
            let fs: Vec<&str> = ev_fs.iter().map(|(_, f)| *f).collect();
            let st = lcp(&fs);
            if st.chars().count() >= 2 {
                for (ev, f) in ev_fs {
                    if let Some(suf) = f.strip_prefix(&st) {
                        if !classes.is_empty() {
                            observations
                                .entry((ctx.clone(), ev.clone()))
                                .or_default()
                                .push((*f, suf));
                        }
                        *raw_end_cnt
                            .entry((ctx.clone(), ev.clone()))
                            .or_default()
                            .entry(suf.to_string())
                            .or_default() += 1;
                    }
                }
            }
        }
    }
    if raw_end_cnt.is_empty() {
        return None;
    }
    let mode_end: BTreeMap<(String, String), String> = raw_end_cnt
        .into_iter()
        .filter_map(|(k, cnt)| {
            let (best, _) = cnt
                .into_iter()
                .max_by(|(s1, c1), (s2, c2)| c1.cmp(c2).then_with(|| s2.cmp(s1)))?;
            let template = match observations.get(&k) {
                Some(obs) if !harmony_only.is_empty() => {
                    harmonic_template(&best, obs, &classes, &harmony_only)
                }
                _ => best,
            };
            Some((k, template))
        })
        .collect();

    // Pass 2: re-segment every `(lemma, ctx)` consistently. Prefer stripping
    // modal endings when all forms in the group yield the same stem (prevents
    // partial-paradigm LCPs from swallowing a shared ending vowel), and recover
    // single-form groups as well.
    let mut stem_rows: Vec<(String, String, String)> = Vec::new();
    let mut end_pairs_ctx: BTreeMap<(String, String), Vec<(String, Ending)>> = BTreeMap::new();
    let mut end_pairs_ev: BTreeMap<String, Vec<(String, Ending)>> = BTreeMap::new();

    for ((lemma, ctx), ev_fs) in &by_lc {
        let mut stripped: Option<&str> = None;
        let mut consistent = !ev_fs.is_empty();
        for (ev, f) in ev_fs {
            let Some(esuf) = mode_end.get(&(ctx.clone(), ev.clone())) else {
                consistent = false;
                break;
            };
            let Some(st) = strip_ending(f, esuf, &harmony_only) else {
                consistent = false;
                break;
            };
            if st.chars().count() < 2 {
                consistent = false;
                break;
            }
            match stripped {
                None => stripped = Some(st),
                Some(prev) if prev != st => {
                    consistent = false;
                    break;
                }
                _ => {}
            }
        }
        let stem_opt: Option<String> = if consistent {
            stripped.map(str::to_string)
        } else if ev_fs.len() >= 2 {
            let fs: Vec<&str> = ev_fs.iter().map(|(_, f)| *f).collect();
            let st = lcp(&fs);
            (st.chars().count() >= 2).then_some(st)
        } else {
            None
        };
        let Some(st) = stem_opt else { continue };
        stem_rows.push(((*lemma).to_string(), ctx.clone(), st.clone()));
        for (ev, f) in ev_fs {
            if let Some(suf) = f.strip_prefix(&st) {
                let ending = if let Some(template) =
                    mode_end.get(&(ctx.clone(), ev.clone())).filter(|template| {
                        !harmony_only.is_empty()
                            && strip_ending(f, template, &harmony_only) == Some(st.as_str())
                    }) {
                    Ending::Template(template.clone())
                } else if !harmony_only.is_empty() {
                    Ending::Literal(suf.to_string())
                } else {
                    Ending::Apply(suf.to_string())
                };
                end_pairs_ctx
                    .entry((ctx.clone(), ev.clone()))
                    .or_default()
                    .push((st.clone(), ending.clone()));
                end_pairs_ev
                    .entry(ev.clone())
                    .or_default()
                    .push((st.clone(), ending));
            }
        }
    }
    if stem_rows.is_empty() {
        return None;
    }

    let end_rules_ctx = end_pairs_ctx
        .into_iter()
        .map(|(k, ps)| {
            let refs: Vec<(&str, Ending)> =
                ps.iter().map(|(st, s)| (st.as_str(), s.clone())).collect();
            (k, EdgeRules::learn_suffix(&refs))
        })
        .collect();
    let end_rules_ev = end_pairs_ev
        .into_iter()
        .map(|(k, ps)| {
            let refs: Vec<(&str, Ending)> =
                ps.iter().map(|(st, s)| (st.as_str(), s.clone())).collect();
            (k, EdgeRules::learn_suffix(&refs))
        })
        .collect();

    Some(StemDecomposition {
        stem_rows,
        endings: EndingTable {
            end_dim,
            harmony: harmony_only,
            program: None,
            end_rules_ctx,
            end_rules_ev,
        },
    })
}

impl StemDecomposition {
    /// Learn seam and tier laws from the ending table's residuals on fit rows.
    pub fn post_laws(&self, samples: &[Sample<'_>]) -> Vec<Change> {
        let stems: BTreeMap<_, _> = self
            .stem_rows
            .iter()
            .map(|(lemma, ctx, stem)| ((lemma.as_str(), ctx.as_str()), stem.as_str()))
            .collect();
        let pairs: Vec<_> = samples
            .iter()
            .filter_map(|s| {
                let (ctx, ev) = self.endings.split(&s.atoms)?;
                let &stem = stems.get(&(s.lemma, ctx.as_str()))?;
                let Ending::Apply(ending) = self.endings.ending(&ctx, &ev, stem)? else {
                    return None;
                };
                (!s.form.contains(' ')).then_some((s.lemma, stem, ending.as_str(), s.form))
            })
            .collect();
        laws::learn_at_seams(&pairs)
    }
}

/// Stem-context × Agreement-ending compositional realizer: pools all cells
/// sharing stem-governing features (e.g. tense/derivation/voice) into one
/// dense stem operator (factoring prefix edits like augment/reduplication from
/// suffix edits) and learns agreement endings conditioned on stem context +
/// stem tail (with backoff to agreement value alone).
#[derive(Debug, Clone)]
pub struct StemEnding {
    stem_pref_rules: BTreeMap<String, EdgeRules<EdgeEdit>>,
    stem_suf_rules: BTreeMap<String, EdgeRules<EdgeEdit>>,
    endings: EndingTable,
}

impl StemEnding {
    pub fn learn(samples: &[Sample<'_>]) -> Option<StemEnding> {
        let decomp = decompose_stems(samples)?;
        let mut stem_pref_pairs: BTreeMap<String, Vec<(&str, EdgeEdit)>> = BTreeMap::new();
        let mut stem_suf_pairs: BTreeMap<String, Vec<(&str, EdgeEdit)>> = BTreeMap::new();
        for (lemma, ctx, st) in &decomp.stem_rows {
            let e = Edit::extract(lemma, st);
            stem_pref_pairs
                .entry(ctx.clone())
                .or_default()
                .push((lemma.as_str(), (e.pref_del, e.pref_add)));
            stem_suf_pairs
                .entry(ctx.clone())
                .or_default()
                .push((lemma.as_str(), (e.suf_del, e.suf_add)));
        }
        let stem_pref_rules = stem_pref_pairs
            .into_iter()
            .map(|(ctx, ps)| (ctx, EdgeRules::learn_prefix(&ps)))
            .collect();
        let stem_suf_rules = stem_suf_pairs
            .into_iter()
            .map(|(ctx, ps)| (ctx, EdgeRules::learn_suffix(&ps)))
            .collect();
        Some(StemEnding {
            stem_pref_rules,
            stem_suf_rules,
            endings: decomp.endings,
        })
    }

    pub fn predict(&self, lemma: &str, atoms: &[String]) -> Option<String> {
        let (ctx, ev) = self.endings.split(atoms)?;
        let (pref_del, pref_add) = self.stem_pref_rules.get(&ctx)?.predict(lemma)?;
        let (suf_del, suf_add) = self.stem_suf_rules.get(&ctx)?.predict(lemma)?;
        let stem = Edit {
            pref_del: *pref_del,
            pref_add: pref_add.clone(),
            suf_del: *suf_del,
            suf_add: suf_add.clone(),
        }
        .apply(lemma)?;
        self.endings.combine(&ctx, &ev, &stem)
    }

    pub fn summary(&self) -> String {
        format!(
            "StemEnding(dim={}, stem_ctxs={}, end_tables={})",
            self.endings.end_dim(),
            self.stem_suf_rules.len(),
            self.endings.end_tables_len()
        )
    }
}

/// A learned compositional feature-factored realizer for one part of speech.
#[derive(Debug, Clone)]
pub enum Factored {
    PrefixSlots(Box<PrefixSlots>),
    StemEnding(StemEnding),
}

impl Factored {
    /// Learn all candidate factored realizers applicable to `samples`.
    pub fn candidates(samples: &[Sample<'_>]) -> Vec<Factored> {
        let mut out = Vec::new();
        if let Some(p) = PrefixSlots::learn(samples) {
            out.push(Factored::PrefixSlots(Box::new(p)));
        }
        if let Some(s) = StemEnding::learn(samples) {
            out.push(Factored::StemEnding(s));
        }
        out
    }

    /// Predict the inflected form for `(lemma, atoms)`, including unseen
    /// combinations of seen feature values.
    pub fn predict(&self, lemma: &str, atoms: &[String]) -> Option<String> {
        match self {
            Factored::PrefixSlots(p) => p.predict(lemma, atoms),
            Factored::StemEnding(s) => s.predict(lemma, atoms),
        }
    }

    /// Concise human-readable summary for diagnostics.
    pub fn summary(&self) -> String {
        match self {
            Factored::PrefixSlots(p) => p.summary(),
            Factored::StemEnding(s) => s.summary(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harmonic_endings_recover_singletons_and_round_trip() {
        let harmony = Change::Harmony {
            tier: vec!['a', 'e'],
            map: vec![
                ('A', None, 'a'),
                ('A', Some('a'), 'a'),
                ('A', Some('e'), 'e'),
            ],
            adjacent: false,
        };
        let mut forms = Vec::new();
        for n in 0..31 {
            let vowel = if n < 20 { 'a' } else { 'e' };
            let stem = format!("b{vowel}t{n}");
            for (i, c) in ['f', 'k', 'm', 's'].into_iter().enumerate() {
                if n != 30 || i == 0 {
                    forms.push((stem.clone(), format!("D({i})"), format!("{stem}{c}{vowel}")));
                }
            }
        }
        let samples = forms
            .iter()
            .map(|(lemma, ev, form)| Sample {
                lemma,
                atoms: vec![ev.clone(), "V".into()],
                form,
            })
            .collect::<Vec<_>>();
        let literal = decompose_stems(&samples).expect("literal decomposition");
        let mut harmonic = decompose_stems_with_harmony(&samples, std::slice::from_ref(&harmony))
            .expect("harmonic decomposition");
        assert!(harmonic.stem_rows.len() > literal.stem_rows.len());
        for (stem, ev, form) in forms {
            assert_eq!(
                harmonic.endings.combine("V", &ev, &stem).as_ref(),
                Some(&form)
            );
        }
        assert_eq!(
            harmonic.endings.combine("V", "D(0)", "bet99").as_deref(),
            Some("bet99fe")
        );
        // A marked stem must not leak an unexpanded harmony class symbol.
        assert_eq!(harmonic.endings.combine("V", "D(0)", "b°et99"), None);
        // Installing seam laws on a harmony-template table must be rejected so
        // its harmony expander cannot be detached.
        let seam = laws::learn_at_seams(&[
            ("kat", "kat", "da", "kada"),
            ("bat", "bat", "da", "bada"),
            ("mat", "mat", "da", "mada"),
            ("sat", "sat", "da", "sada"),
        ]);
        assert!(!seam.is_empty());
        assert!(!harmonic.endings.set_laws(&seam));
        assert_eq!(
            harmonic.endings.combine("V", "D(0)", "Abet").as_deref(),
            Some("Abetfe")
        );
        // Surface literal colliding with the harmony class symbol (`A`) must not
        // bypass the active harmony expander's round-trip check.
        assert_eq!(
            strip_ending("bete", "A", std::slice::from_ref(&harmony)),
            Some("bet")
        );
        assert_eq!(
            strip_ending("betA", "A", std::slice::from_ref(&harmony)),
            None
        );

        // Adjacent copy harmony must read the original stem verbatim without
        // rewriting a literal class character at the stem's end (`pinT` + `Ting` -> `pinTting`).
        let adj_copy = Change::Harmony {
            tier: vec!['n'],
            map: vec![('T', Some('n'), 'n'), ('T', None, 't')],
            adjacent: true,
        };
        assert_eq!(
            expand_harmony_ending("pin", "Ting", std::slice::from_ref(&adj_copy)).as_deref(),
            Some("pinning")
        );
        assert_eq!(
            expand_harmony_ending("pinT", "Ting", std::slice::from_ref(&adj_copy)).as_deref(),
            Some("pinTting")
        );

        // A multi-form group whose raw suffix literally collides with a harmony
        // class symbol (`A`) must stay literal through `EndingTable::combine`.
        let mut collided = Vec::new();
        for n in 0..30 {
            let stem = format!("z{n}et");
            for (i, suf) in ["A", "x", "y", "z"].into_iter().enumerate() {
                collided.push((stem.clone(), format!("D({i})"), format!("{stem}{suf}")));
            }
        }
        let col_samples = collided
            .iter()
            .map(|(lemma, ev, form)| Sample {
                lemma,
                atoms: vec![ev.clone(), "V".into()],
                form,
            })
            .collect::<Vec<_>>();
        let col_decomp = decompose_stems_with_harmony(
            &col_samples,
            &[Change::Harmony {
                tier: vec!['a', 'e'],
                map: vec![
                    ('A', None, 'a'),
                    ('A', Some('a'), 'a'),
                    ('A', Some('e'), 'e'),
                ],
                adjacent: false,
            }],
        )
        .expect("collided decomposition");
        assert_eq!(
            col_decomp.endings.combine("V", "D(0)", "z0et").as_deref(),
            Some("z0etA")
        );
        // Harmony expansion must preserve a literal class symbol inside an unseen stem.
        assert_eq!(
            col_decomp.endings.combine("V", "D(1)", "Azet").as_deref(),
            Some("Azetx")
        );
        assert_eq!(
            harmonic.endings.combine("V", "D(0)", "Abet").as_deref(),
            Some("Abetfe")
        );
    }

    #[test]
    fn stem_ending_factors_sparse_tense_by_person_and_generalizes_zero_shot() {
        // Synthetic language with 2 tenses (`PRS` stem `-a`, `FUT` stem `-isy`) x
        // 4 persons (`NOM(1,SG)` `-mi`, `NOM(2,SG)` `-si`, `NOM(3,SG)` `-ti`, `NOM(3,PL)` `-nti`).
        // Withhold `(FUT, NOM(3,PL))` completely from training to test zero-shot composition!
        let roots = [
            "bhar", "gam", "pat", "vad", "car", "nam", "pac", "yaj", "han", "man", "tan", "jan",
            "kram", "bhav", "nay", "jay", "srav", "drav", "smar", "tar", "har", "kar", "dar",
            "par", "sar", "var", "mar", "gar", "cal", "gal",
        ];
        let mut samples = Vec::new();
        let mut forms = Vec::new();
        for (tense, st_add) in [("PRS", "a"), ("FUT", "isy")] {
            for (nom, end) in [
                ("NOM(1,SG)", "mi"),
                ("NOM(2,SG)", "si"),
                ("NOM(3,SG)", "ti"),
                ("NOM(3,PL)", "nti"),
            ] {
                if tense == "FUT" && nom == "NOM(3,PL)" {
                    continue; // unseen feature bundle!
                }
                for &r in &roots {
                    forms.push((
                        r,
                        vec!["V".to_string(), tense.to_string(), nom.to_string()],
                        format!("{r}{st_add}{end}"),
                    ));
                }
            }
        }
        for (l, a, f) in &forms {
            samples.push(Sample {
                lemma: l,
                atoms: a.clone(),
                form: f.as_str(),
            });
        }
        let model = StemEnding::learn(&samples).expect("learns stem x ending");
        // Seen bundle on an unseen lemma:
        assert_eq!(
            model
                .predict("khal", &["V".into(), "FUT".into(), "NOM(2,SG)".into()])
                .as_deref(),
            Some("khalisysi")
        );
        // Unseen bundle `(FUT, NOM(3,PL))` on an unseen lemma:
        assert_eq!(
            model
                .predict("khal", &["V".into(), "FUT".into(), "NOM(3,PL)".into()])
                .as_deref(),
            Some("khalisynti")
        );
        // `decompose_stems` produces clean `(lemma, stem_ctx, stem)` rows and
        // an `EndingTable` that composes zero-shot endings with any stem model:
        let decomp = decompose_stems(&samples).expect("decomposes stems");
        assert_eq!(decomp.endings.end_dim(), "NOM");
        assert!(
            decomp
                .stem_rows
                .iter()
                .any(|(l, c, s)| l == "bhar" && c == "FUT;V" && s == "bharisy")
        );
        let (ctx, ev) = decomp
            .endings
            .split(&["V".into(), "FUT".into(), "NOM(3,PL)".into()])
            .expect("splits unique agreement head");
        assert_eq!(
            decomp.endings.combine(&ctx, &ev, "khalisy").as_deref(),
            Some("khalisynti")
        );
        // Unseen agreement value abstains cleanly:
        assert_eq!(decomp.endings.combine(&ctx, "NOM(1,DU)", "khalisy"), None);
        // Repeated agreement heads abstain rather than silently dropping the first:
        assert_eq!(
            decomp.endings.split(&[
                "V".into(),
                "FUT".into(),
                "NOM(UNSEEN)".into(),
                "NOM(2,SG)".into()
            ]),
            None
        );
        assert_eq!(
            model.predict(
                "khal",
                &[
                    "V".into(),
                    "FUT".into(),
                    "NOM(UNSEEN)".into(),
                    "NOM(2,SG)".into()
                ]
            ),
            None
        );

        // Multi-word analytic rows with a higher-cardinality head must be
        // excluded before dimension selection and never enter `stem_rows`:
        let mut with_analytic = samples.clone();
        let analytic_vals = [
            "AUX(A)", "AUX(B)", "AUX(C)", "AUX(D)", "AUX(E)", "AUX(F)", "AUX(G)", "AUX(H)",
        ];
        let mut analytic_forms = Vec::new();
        for &r in &roots {
            for (j, &av) in analytic_vals.iter().enumerate() {
                analytic_forms.push((
                    r,
                    vec!["V".to_string(), "NEG".to_string(), av.to_string()],
                    format!("aux{j} {r}a"),
                ));
            }
        }
        for (l, a, f) in &analytic_forms {
            with_analytic.push(Sample {
                lemma: l,
                atoms: a.clone(),
                form: f.as_str(),
            });
        }
        let decomp_filtered =
            decompose_stems(&with_analytic).expect("ignores multi-word rows during end_dim pick");
        assert_eq!(decomp_filtered.endings.end_dim(), "NOM");
        assert!(
            !decomp_filtered
                .stem_rows
                .iter()
                .any(|(_, c, _)| c.contains("NEG"))
        );
        // Fewer than 100 single-word rows returns `None` even with many multi-word rows:
        let mostly_analytic: Vec<Sample<'_>> = analytic_forms
            .iter()
            .map(|(l, a, f)| Sample {
                lemma: l,
                atoms: a.clone(),
                form: f.as_str(),
            })
            .collect();
        assert!(decompose_stems(&mostly_analytic).is_none());
    }

    #[test]
    fn prefix_slots_handles_two_word_long_auxiliaries_and_invariant_aux() {
        let noms = [
            ("NOM(1,SG)", "ni", "si"),
            ("NOM(2,SG)", "u", "hu"),
            ("NOM(3,SG)", "a", "ha"),
            ("NOM(1,PL)", "tu", "hatu"),
            ("NOM(2,PL)", "m", "ham"),
            ("NOM(3,PL)", "wa", "hawa"),
            ("NOM(C7)", "ki", "haki"),
        ];
        let prims = [
            ("PRIM(1,SG)", "ni"),
            ("PRIM(2,SG)", "ku"),
            ("PRIM(3,SG)", "m"),
            ("PRIM(1,PL)", "tu"),
            ("PRIM(2,PL)", "wa"),
            ("PRIM(3,PL)", "zi"),
            ("PRIM(C7)", "ki"),
        ];
        let lemmas = ["penda", "soma", "leta", "pika", "taka", "fika"];
        let mut owned = Vec::new();
        for (ni, &(n_tag, pos_p, neg_p)) in noms.iter().enumerate() {
            for (pi, &(p_tag, o_p)) in prims.iter().enumerate() {
                let lem = lemmas[(ni + pi) % lemmas.len()];
                // 1-word positive & negative TAMs so 1-char clustering separates pos vs ha-neg.
                owned.push((
                    lem,
                    vec![
                        "V".into(),
                        "POS".into(),
                        "PRS".into(),
                        n_tag.into(),
                        p_tag.into(),
                    ],
                    format!("{pos_p}na{o_p}{lem}"),
                ));
                owned.push((
                    lem,
                    vec![
                        "V".into(),
                        "POS".into(),
                        "PST".into(),
                        n_tag.into(),
                        p_tag.into(),
                    ],
                    format!("{pos_p}li{o_p}{lem}"),
                ));
                // 2-word with >10-char auxiliary TAM piece ("singalikuwa" = 11 chars).
                if !(n_tag == "NOM(C7)" && p_tag == "PRIM(1,PL)") {
                    owned.push((
                        lem,
                        vec![
                            "V".into(),
                            "NEG".into(),
                            "COND".into(),
                            "PST".into(),
                            n_tag.into(),
                            p_tag.into(),
                        ],
                        format!("{pos_p}singalikuwa {pos_p}me{o_p}{lem}"),
                    ));
                }
                // 2-word with invariant auxiliary ("huwa") + negative main-word subject prefix.
                if !(n_tag == "NOM(1,SG)" && p_tag == "PRIM(C7)") {
                    owned.push((
                        lem,
                        vec![
                            "V".into(),
                            "NEG".into(),
                            "HAB".into(),
                            "PRS".into(),
                            n_tag.into(),
                            p_tag.into(),
                        ],
                        format!("huwa {neg_p}{o_p}{lem}"),
                    ));
                }
            }
        }
        let samples: Vec<Sample<'_>> = owned
            .iter()
            .map(|(l, a, f)| Sample {
                lemma: l,
                atoms: a.clone(),
                form: f.as_str(),
            })
            .collect();
        let model = PrefixSlots::learn(&samples).expect("learns 2-word prefix slots");
        // Zero-shot unseen combination with 11-char auxiliary piece:
        assert_eq!(
            model
                .predict(
                    "jenga",
                    &[
                        "V".into(),
                        "NEG".into(),
                        "COND".into(),
                        "PST".into(),
                        "NOM(C7)".into(),
                        "PRIM(1,PL)".into(),
                    ]
                )
                .as_deref(),
            Some("kisingalikuwa kimetujenga")
        );
        // Zero-shot unseen combination with invariant auxiliary + negative subject prefix:
        assert_eq!(
            model
                .predict(
                    "jenga",
                    &[
                        "V".into(),
                        "NEG".into(),
                        "HAB".into(),
                        "PRS".into(),
                        "NOM(1,SG)".into(),
                        "PRIM(C7)".into(),
                    ]
                )
                .as_deref(),
            Some("huwa sikijenga")
        );
    }

    #[test]
    fn prefix_slots_em_discovers_agglutinative_order_and_generalizes_unseen_bundles() {
        // Synthetic Swahili-like prefixing language:
        //   form = Subj(NOM) + Tense(TAM) + Obj(PRIM) + lemma
        // Train on a sparse subset of NOM x TAM x PRIM; verify zero-shot prediction
        // on a completely unseen combination!
        let noms = [
            ("NOM(1,SG)", "ni"),
            ("NOM(2,SG)", "u"),
            ("NOM(3,SG)", "a"),
            ("NOM(1,PL)", "tu"),
            ("NOM(2,PL)", "m"),
            ("NOM(3,PL)", "wa"),
            ("NOM(C7)", "ki"),
        ];
        let prims = [
            ("PRIM(1,SG)", "ni"),
            ("PRIM(2,SG)", "ku"),
            ("PRIM(3,SG)", "m"),
            ("PRIM(1,PL)", "tu"),
            ("PRIM(2,PL)", "wa"),
            ("PRIM(3,PL)", "wa"),
            ("PRIM(C7)", "ki"),
        ];
        // Include an unmarked TAM (empty tense slot) alongside marked TAMs so we
        // can verify that unseen feature atoms (e.g. `OPT`) abstain rather than
        // silently collapsing onto the unmarked `"NONE"` slot.
        let tams: [(&str, &str); 4] = [("", ""), ("PRS", "na"), ("PST", "li"), ("FUT", "ta")];
        let lemmas = ["penda", "soma", "leta", "pika", "taka", "fika"];
        let mut owned = Vec::new();
        for (ni, &(n_tag, n_p)) in noms.iter().enumerate() {
            for (ti, &(t_tag, t_p)) in tams.iter().enumerate() {
                for (pi, &(p_tag, p_p)) in prims.iter().enumerate() {
                    // Hold out `(NOM(C7), FUT, PRIM(C7))` completely!
                    if n_tag == "NOM(C7)" && t_tag == "FUT" && p_tag == "PRIM(C7)" {
                        continue;
                    }
                    let lem = lemmas[(ni + ti + pi) % lemmas.len()];
                    let mut atoms = vec!["V".to_string(), n_tag.to_string(), p_tag.to_string()];
                    if !t_tag.is_empty() {
                        atoms.push(t_tag.to_string());
                    }
                    owned.push((lem, atoms, format!("{n_p}{t_p}{p_p}{lem}")));
                }
            }
        }
        let samples: Vec<Sample<'_>> = owned
            .iter()
            .map(|(l, a, f)| Sample {
                lemma: l,
                atoms: a.clone(),
                form: f.as_str(),
            })
            .collect();
        let model = PrefixSlots::learn(&samples).expect("learns prefix slots via EM");
        // Zero-shot unseen combination on an unseen lemma:
        assert_eq!(
            model
                .predict(
                    "jenga",
                    &[
                        "V".into(),
                        "FUT".into(),
                        "NOM(C7)".into(),
                        "PRIM(C7)".into()
                    ]
                )
                .as_deref(),
            Some("kitakijenga")
        );
        // Unmarked TAM succeeds, while adding an unseen atom (`OPT`) abstains:
        assert_eq!(
            model
                .predict("jenga", &["V".into(), "NOM(C7)".into(), "PRIM(C7)".into()])
                .as_deref(),
            Some("kikijenga")
        );
        assert_eq!(
            model.predict(
                "jenga",
                &[
                    "V".into(),
                    "OPT".into(),
                    "NOM(C7)".into(),
                    "PRIM(C7)".into()
                ]
            ),
            None
        );
        // Repeated learning is strictly deterministic:
        let model2 = PrefixSlots::learn(&samples).expect("deterministic refit");
        assert_eq!(model.summary(), model2.summary());
        assert_eq!(
            model.predict(
                "jenga",
                &[
                    "V".into(),
                    "FUT".into(),
                    "NOM(C7)".into(),
                    "PRIM(C7)".into()
                ]
            ),
            model2.predict(
                "jenga",
                &[
                    "V".into(),
                    "FUT".into(),
                    "NOM(C7)".into(),
                    "PRIM(C7)".into()
                ]
            )
        );
    }

    #[test]
    fn edit_extract_apply_round_trips_and_rejects_overflow() {
        let pairs = [
            ("", ""),
            ("", "abc"),
            ("abc", ""),
            ("abc", "xyz"),
            ("penda", "ninakupenda"),
            ("अङ्ग्", "आङ्गयिष्ये"),
            ("e\u{0301}crire", "écrirai"),
        ];
        for (src, dst) in pairs {
            let e = Edit::extract(src, dst);
            assert_eq!(e.apply(src).as_deref(), Some(nfc(dst).as_str()));
        }
        let huge = Edit {
            pref_del: usize::MAX,
            suf_del: 1,
            pref_add: String::new(),
            suf_add: String::new(),
        };
        assert_eq!(huge.apply("abc"), None);
    }

    #[test]
    fn em_segment_ignores_unreachable_rows_without_flattening_ll() {
        // One unreachable outlier string (> k_slots * max_piece) must not drown out
        // the log-likelihood comparison over reachable rows.
        let strings = vec![
            "ab".to_string(),
            "ac".to_string(),
            "db".to_string(),
            "dc".to_string(),
            "xxxxxxxxxxxx".to_string(), // len 12 > 2 * max_piece(4)
        ];
        let good_vt = vec![
            vec!["A".into(), "B".into()],
            vec!["A".into(), "C".into()],
            vec!["D".into(), "B".into()],
            vec!["D".into(), "C".into()],
            vec!["A".into(), "B".into()],
        ];
        let bad_vt = vec![
            vec!["B".into(), "A".into()],
            vec!["C".into(), "A".into()],
            vec!["B".into(), "D".into()],
            vec!["C".into(), "D".into()],
            vec!["B".into(), "A".into()],
        ];
        let (_, ll_good) = em_segment(&strings, &good_vt, 2, 4, 6);
        let (_, ll_bad) = em_segment(&strings, &bad_vt, 2, 4, 6);
        assert!(ll_good > -100.0 && ll_bad > -100.0);
        assert!(ll_good > ll_bad);
    }
}
