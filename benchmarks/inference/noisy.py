"""Noisy-report inference: a joint latent class x report-validity model (stdlib only).

Generative story for one call ``infer(x, s, t, reports, menu)``, conditional on the
public source menu M (sorted, distinct, contains every reported spelling):

1. Hypothesis h. Known class c from training with prior weight n_c (its count), or the
   novel residual state with total weight ``alpha``. A known class fixes a set V_h of
   valid source spellings (legitimate variants) and a set T_h of target spellings. In
   the novel state the true source form f is either a menu item, with prior
   (1-eta)/|M| each, or OFF, an unseen form outside the menu, with prior eta. Its
   target comes from pooled slot-to-slot transfer rules learned from training: s->t
   when f is on the menu, citation->t when f is OFF. Transfer mass that does not fire,
   plus ``beta`` smoothing, stays as the residual.
2. Each distinct lineage j has validity z_j ~ Bernoulli(pi_j), where pi_j is its badge.
3. Emission over M + {OFF}:
   - valid: uniform over V_h, and a form outside M counts as OFF;
   - corrupt: C_h on W_h = M minus V_h, which gives zero probability to every valid
     form. C_h = lam * G + (1 - lam) * U. G is grammar-supported misinformation: the
     class mass that predicts w as the source form of x, normalised over W_h. U is
     uniform over W_h. If G has no support on W_h, C_h = U. If W_h is empty, all
     corrupt mass goes to OFF.
4. Regime. With probability 1 - sigma corrupt lineages draw independently. With
   probability sigma there is a systematic error: one wrong form w ~ C_h is drawn per
   call, and every corrupt lineage emits that w. So agreeing corrupt reports are not
   multiplied as independent evidence.
5. Copies. Exact repeats of (spelling, badge, lineage ID) are one observation. Reusing
   an ID with a different spelling or badge raises ValueError.

Outputs: P(target spelling), P(z_j = 1) per lineage ID, and the residual target mass.
With variants, a known class splits its mass uniformly over T_h, so the numbers are
probabilities of one sampled attested variant, not of acceptability.

Assumptions:
- Classes are exact suffix-diff signatures. All strips in a signature are suffixes of
  each training citation that has it, so the longest strip alone decides applicability.
- Nothing is learned from reports and no grammar is consulted.
- The menu is honest public data. M plus OFF is the closed observation space.

Falsifiers and hazards:
- With one report, posterior odds of a minority class against a majority class are
  n_min * pi * v / (n_maj * (1 - pi) * C_maj(o)). When the minority's form is also a
  grammar-supported error under the majority (G is large), a real minority and a
  plausible wrong report have the same view. Calibration depends on lam, sigma and
  eta, which clean training data cannot identify.
- The uniform corruption term is 1/|W_h|, so menu size and composition are evidence. A
  menu built from hidden answers leaks them.
- The shared regime correlates the wrong spelling, NOT the Bernoulli validity
  flags. Agreement across distinct IDs can still drive posterior validity to
  one. For copies of the same original use the same ID, not just sigma=1.
- Exact signatures fragment classes. Unseen endings fall to the novel state.
- Target probabilities are not acceptability credits.
"""
from collections import Counter, defaultdict
import math

STAT_KEYS = ("calls", "reports", "lineages", "duplicate_reports", "class_hypotheses",
             "novel_hypotheses", "no_class_match", "empty_reports", "cache_hits",
             "cache_misses")
MAX_LINEAGES = 256


def diff(a, b):
    p, n = 0, min(len(a), len(b))
    while p < n and a[p] == b[p]:
        p += 1
    return a[p:], b[p:]


def apply(rule, x):
    strip, app = rule
    if not x.endswith(strip):
        return None
    return x[:len(x) - len(strip)] + app


def _is_text(v):
    return isinstance(v, str) and len(v) > 0


def _prob(v, lo_open, hi_open, name, lo=0.0, hi=1.0):
    if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v):
        raise ValueError(f"{name} must be a finite number, got {v!r}")
    if (v <= lo if lo_open else v < lo) or (v >= hi if hi_open else v > hi):
        raise ValueError(f"{name} out of range: {v!r}")
    return float(v)


def _excl(fs):
    """Total product and leave-one-out products, O(n)."""
    n = len(fs)
    pre, suf = [1.0] * (n + 1), [1.0] * (n + 1)
    for i in range(n):
        pre[i + 1] = pre[i] * fs[i]
    for i in range(n - 1, -1, -1):
        suf[i] = suf[i + 1] * fs[i]
    return pre[n], [pre[i] * suf[i + 1] for i in range(n)]


class Model:
    def __init__(self, train, alpha=1.0, beta=1.0, sigma=0.25, lam=0.5, eta=0.5,
                 cache_size=4096):
        self.alpha = _prob(alpha, True, False, "alpha", hi=math.inf)
        self.beta = _prob(beta, False, False, "beta", hi=math.inf)
        self.sigma = _prob(sigma, False, False, "sigma")
        self.lam = _prob(lam, False, True, "lam")       # lam < 1 keeps C_h > 0 on W_h
        self.eta = _prob(eta, True, True, "eta")
        self.cache_size = int(cache_size)
        self._stats = {k: 0 for k in STAT_KEYS}
        self._cache = {}
        classes = Counter()
        trans = defaultdict(lambda: defaultdict(Counter))  # (a,b) -> strip -> app -> w
        total = Counter()
        for row in train:
            if not (isinstance(row, (tuple, list)) and len(row) == 2):
                raise ValueError(f"training row must be (citation, cells): {row!r}")
            x, cells = row
            if not _is_text(x) or not isinstance(cells, (list, tuple)) or len(cells) != 7:
                raise ValueError(f"bad training row for {x!r}")
            if list(cells[0]) != [x]:
                raise ValueError(f"cells[0] must be [citation] for {x!r}")
            for k, cell in enumerate(cells):
                if not isinstance(cell, (list, tuple)) or not cell or \
                        not all(_is_text(v) for v in cell):
                    raise ValueError(f"cell {k} of {x!r} must be a nonempty list of spellings")
            cells = [sorted(set(c)) for c in cells]
            sig = tuple(tuple(sorted({diff(x, v) for v in cells[k]})) for k in range(1, 7))
            classes[sig] += 1
            for a in range(7):
                for b in range(1, 7):
                    if a == b:
                        continue
                    w = 1.0 / (len(cells[a]) * len(cells[b]))
                    for u in cells[a]:
                        for v in cells[b]:
                            st, ap = diff(u, v)
                            trans[a, b][st][ap] += w
                    total[a, b] += 1.0
        if not classes:
            raise ValueError("empty training set")
        self.by_strip = defaultdict(list)
        for sig in sorted(classes):
            key = max((st for rs in sig for st, _ in rs), key=len)
            self.by_strip[key].append((sig, classes[sig]))
        self.by_strip = dict(self.by_strip)
        self.trans = {k: {st: dict(c) for st, c in v.items()} for k, v in trans.items()}
        self.trans_total = dict(total)

    def stats(self):
        return dict(self._stats)

    def _match(self, x):
        hit = self._cache.get(x)
        if hit is not None:
            self._stats["cache_hits"] += 1
            return hit
        self._stats["cache_misses"] += 1
        out = []
        for i in range(len(x) + 1):
            for sig, n in self.by_strip.get(x[i:], ()):
                forms = tuple(tuple(sorted({apply(r, x) for r in rs} - {None, ''})) for rs in sig)
                # A deletion can consume an entire shorter citation. Do not
                # let that class emit an empty string or depend on the target.
                if all(forms):
                    out.append((forms, n))
        if len(self._cache) >= self.cache_size:
            self._cache.clear()
        self._cache[x] = out
        return out

    def _transfer(self, f, a, b):
        tbl = self.trans.get((a, b), {})
        z = self.trans_total.get((a, b), 0.0) + self.beta
        out = defaultdict(float)
        if z <= 0.0:
            return {}, 1.0
        for i in range(len(f) + 1):
            for ap, k in tbl.get(f[i:], {}).items():
                y = f[:i] + ap
                if y:
                    out[y] += k / z
        return dict(out), max(0.0, 1.0 - sum(out.values()))

    def _validate(self, x, s, t, reports, menu):
        if not _is_text(x):
            raise ValueError(f"citation must be a nonempty string: {x!r}")
        for name, v in (("s", s), ("t", t)):
            if isinstance(v, bool) or not isinstance(v, int) or not 1 <= v <= 6:
                raise ValueError(f"{name} must be an int in 1..6: {v!r}")
        if s == t:
            raise ValueError("source and target slots must differ")
        if not isinstance(menu, (list, tuple)) or len(menu) < 2 or \
                not all(_is_text(m) for m in menu) or \
                any(menu[i] >= menu[i + 1] for i in range(len(menu) - 1)):
            raise ValueError("menu must be a sorted list of >= 2 unique nonempty spellings")
        mset = set(menu)
        lin = {}
        for rep in reports:
            if not (isinstance(rep, (tuple, list)) and len(rep) == 3):
                raise ValueError(f"report must be (spelling, badge, lineage): {rep!r}")
            o, p, lid = rep
            if not _is_text(o) or o not in mset:
                raise ValueError(f"reported spelling missing from menu: {o!r}")
            p = _prob(p, True, True, "badge prior")
            if not isinstance(lid, str):
                raise ValueError(f"lineage id must be a string: {lid!r}")
            self._stats["reports"] += 1
            if lid in lin:
                if lin[lid] != (o, p):
                    raise ValueError(f"conflicting reuse of lineage id {lid!r}")
                self._stats["duplicate_reports"] += 1
                continue
            lin[lid] = (o, p)
        if len(lin) > MAX_LINEAGES:
            raise ValueError(f"at most {MAX_LINEAGES} distinct lineages per call")
        return mset, lin

    def infer(self, x, s, t, reports, menu):
        mset, lin = self._validate(x, s, t, reports, menu)
        st = self._stats
        st["calls"] += 1
        ids = sorted(lin)
        obs = [lin[i] for i in ids]
        st["lineages"] += len(ids)
        if not ids:
            st["empty_reports"] += 1
        # Hypotheses: (V, tag) -> prior weight, with target distribution.
        prior, target = defaultdict(float), {}
        support = defaultdict(float)
        matched = self._match(x)
        if not matched:
            st["no_class_match"] += 1
        for forms, n in matched:
            V, T = forms[s - 1], forms[t - 1]
            for v in V:
                support[v] += n
            key = (V, ("K", T))
            prior[key] += n
            target[key] = ({y: 1.0 / len(T) for y in T}, 0.0)
        for f in list(menu) + [None]:
            key = ((f,) if f is not None else (), ("N", f))
            prior[key] += self.alpha * (self.eta if f is None else (1 - self.eta) / len(menu))
            target[key] = self._transfer(f, s, t) if f is not None else self._transfer(x, 0, t)
        keys = sorted(prior, key=repr)
        st["class_hypotheses"] += sum(1 for k in keys if k[1][0] == "K")
        st["novel_hypotheses"] += sum(1 for k in keys if k[1][0] == "N")
        g_menu = sum(support[m] for m in menu)
        reported = sorted({o for o, _ in obs})
        # With exclusively shared errors, a single hypothesis must license
        # every distinct spelling except at most one. No posterior exists
        # otherwise. This is a support failure, independent of floating point.
        if self.sigma == 1 and all(len(set(reported).difference(key[0])) > 1 for key in keys):
            raise ValueError('impossible reports under shared corruption')
        # Per hypothesis: per-lineage valid term a_j, corrupt term b_j, and C_h on reported.
        terms = []
        for key in keys:
            V = key[0]
            vs = set(V)
            n_w = len(menu) - sum(1 for v in vs if v in mset)
            g_w = g_menu - sum(support[v] for v in vs if v in mset)

            def corrupt(w, vs=vs, n_w=n_w, g_w=g_w):
                if w in vs or n_w == 0:
                    return 0.0
                u = 1.0 / n_w
                g = support[w] / g_w if g_w > 1e-12 else u
                return self.lam * g + (1.0 - self.lam) * u

            a = [p / len(V) if o in vs else 0.0 for o, p in obs]
            cw = {w: corrupt(w) for w in reported}
            b = [(1.0 - p) * cw[o] for o, p in obs]
            terms.append((key, a, b, cw))
        # Per-lineage scale: every product below has exactly one factor per lineage,
        # so dividing lineage j's factors by m_j rescales all hypotheses equally.
        scale = [max(max(a[j] + b[j], a[j] + 1.0 - obs[j][1]) for _, a, b, _ in terms)
                 for j in range(len(obs))]
        sig = self.sigma
        joint, vjoint = {}, [0.0] * len(obs)
        for key, a, b, cw in terms:
            a = [a[j] / scale[j] for j in range(len(obs))]
            b = [b[j] / scale[j] for j in range(len(obs))]
            p_ind, ex = _excl([a[j] + b[j] for j in range(len(obs))])
            v_ind = [a[j] * ex[j] for j in range(len(obs))]
            all_valid, ex_a = _excl(a)
            rest = max(0.0, 1.0 - sum(cw[w] for w in reported if cw[w] > 0.0))
            p_sys = rest * all_valid
            v_sys = [rest * all_valid] * len(obs)
            for w in reported:
                if cw[w] <= 0.0:
                    continue
                fac = [a[j] + (1.0 - obs[j][1]) / scale[j] * (obs[j][0] == w)
                       for j in range(len(obs))]
                tot, exw = _excl(fac)
                p_sys += cw[w] * tot
                for j in range(len(obs)):
                    v_sys[j] += cw[w] * a[j] * exw[j]
            w0 = prior[key]
            joint[key] = w0 * ((1.0 - sig) * p_ind + sig * p_sys)
            for j in range(len(obs)):
                vjoint[j] += w0 * ((1.0 - sig) * v_ind[j] + sig * v_sys[j])
        z = sum(joint.values())
        if not (z > 0.0 and math.isfinite(z)):
            raise ValueError("evidence underflow: too many conflicting lineages")
        dist, residual = defaultdict(float), 0.0
        for key in keys:
            post = joint[key] / z
            if post == 0.0:
                continue
            tdist, res = target[key]
            for y, p in tdist.items():
                dist[y] += post * p
            residual += post * res
        validity = {ids[j]: min(1.0, max(0.0, vjoint[j] / z)) for j in range(len(obs))}
        return dict(sorted(dist.items())), validity, min(1.0, max(0.0, residual))
