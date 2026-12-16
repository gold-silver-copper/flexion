"""P1: whole-paradigm shared-variable templates (bounded, stdlib only).

Fit, per training paradigm: one segmentation of the citation into <= K spans
(variables x0..xk-1) is chosen jointly for all six cells.  Each cell form is
then a function: a sequence of literals and variable references, where a
variable may be referenced more than once (copying, i.e. reduplication).
Candidate cut points come from maximal citation substrings that occur in any
cell. At most C of them are kept, and every subset of size <= K-1 is scored by
    sum over cells (copied chars - BETA * refs) - GAMMA * spans.
Paradigms whose function tuples (first variants) are identical are merged
into one template. Each variable keeps counts of its exact content, length,
first char and last char.

Use: an unseen citation is segmented against every template by a top-B
dynamic program over spans, with the length window [min-2, max+2] taken from
the variable's seen lengths. Each segmentation is scored as
log prior + sum of variable log scores. A clue (s, form) rescores each
binding by log P(template produces form in cell s), or by MISS if it can't.
Candidates are pooled by log-sum-exp over derivations.

Bounds: K=5 spans, C=8 cut candidates, B=4 beams, NMAX=24 chars for
structure search, POOL=64 derivations per citation, cache of 256 citations.
Fit is O(P * sum_{r<=4} C(C,r) * 6 * m * K), at most 163 subsets per paradigm.
Bind is O(T * K * n * W * B) per new citation, where W is the length window.
"""
import math
import unicodedata
from collections import Counter
from itertools import combinations

K, C, B, NMAX, POOL, CACHE = 5, 8, 4, 24, 64, 256
BETA, GAMMA, MISS = 0.5, 0.25, -12.0


def nfc(s):
    return unicodedata.normalize('NFC', s)


def lse(v):
    m = max(v)
    return m + math.log(sum(math.exp(a - m) for a in v))


def edit(a, b):
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def cut_candidates(cit, forms):
    """Cut points at the ends of maximal citation substrings found in forms."""
    sup, n = Counter(), len(cit)
    for f in forms:
        m = len(f)
        for p in range(m):
            for a in range(n):
                if f[p] != cit[a] or (p and a and f[p - 1] == cit[a - 1]):
                    continue
                b = a
                while b < n and p + b - a < m and f[p + b - a] == cit[b]:
                    b += 1
                for c in (a, b):
                    if 0 < c < n:
                        sup[c] += b - a
    ranked = sorted(sup, key=lambda c: (-sup[c], c))
    return sorted(ranked[:C]), len(ranked) > C


def parse(form, spans):
    """Best cover of form by literals and (repeatable) span references."""
    m = len(form)
    best = [(0.0, None)] + [None] * m
    for i in range(1, m + 1):
        v, bk = best[i - 1][0], (i - 1, None)
        for j, s in enumerate(spans):
            L = len(s)
            if L <= i and form[i - L:i] == s:
                w = best[i - L][0] + L - BETA
                if w > v:
                    v, bk = w, (i - L, j)
        best[i] = (v, bk)
    toks, i = [], m
    while i > 0:
        p, j = best[i][1]
        if j is not None:
            toks.append(j)
        elif toks and isinstance(toks[-1], str):
            toks[-1] = form[p] + toks[-1]
        else:
            toks.append(form[p])
        i = p
    toks.reverse()
    return best[m][0], tuple(toks)


class Template:
    def __init__(self, idx, k):
        self.idx, self.k, self.n = idx, k, 0
        self.vs = [(Counter(), Counter(), Counter(), Counter()) for _ in range(k)]
        self.lo, self.hi = [99] * k, [0] * k
        self.cells = [Counter() for _ in range(7)]

    def add(self, spans, funcs):
        self.n += 1
        for j, s in enumerate(spans):
            ex, ln, fi, la = self.vs[j]
            ex[s] += 1; ln[len(s)] += 1; fi[s[0]] += 1; la[s[-1]] += 1
            self.lo[j] = min(self.lo[j], len(s)); self.hi[j] = max(self.hi[j], len(s))
        for t in range(1, 7):
            for f in funcs[t]:
                self.cells[t][f] += 1

    def vscore(self, j, s):
        ex, ln, fi, la = self.vs[j]
        n = self.n + 1
        pe = (fi[s[0]] + .1) / n * (la[s[-1]] + .1) / n
        pl = (ln[len(s)] + .2) / n
        return math.log((ex[s] + pe * pl) / n)

    def dist(self, t, bd):
        tot, out = sum(self.cells[t].values()), {}
        for f, c in self.cells[t].items():
            y = nfc(''.join(bd[z] if isinstance(z, int) else z for z in f))
            if y:
                out[y] = out.get(y, 0.0) + c / tot
        return out


class Model:
    def __init__(self, train):
        self.st = dict(paradigms=0, templates=0, cut_truncated=0, long_skipped=0,
                       segmentations=0, parse_cells=0, requests=0, cache_hits=0,
                       bind_calls=0, bind_truncated=0, pool_truncated=0,
                       derivations=0, clue_misses=0)
        groups = {}
        for cit, cells in train:
            cit = nfc(cit)
            if not cit:
                continue
            variants = [[nfc(v) for v in (cells[t] if t < len(cells) else []) if v]
                        for t in range(7)]
            first = [v[0] for v in variants[1:] if v]
            spans = (cit,)
            if len(cit) > NMAX:
                self.st['long_skipped'] += 1
            else:
                cuts, trunc = cut_candidates(cit, first)
                self.st['cut_truncated'] += trunc
                bestv = None
                for r in range(min(K - 1, len(cuts)) + 1):
                    for sub in combinations(cuts, r):
                        bd = (0,) + sub + (len(cit),)
                        sp = tuple(cit[bd[i]:bd[i + 1]] for i in range(len(bd) - 1))
                        val = -GAMMA * len(sp)
                        for f in first:
                            val += parse(f, sp)[0]
                        self.st['segmentations'] += 1
                        self.st['parse_cells'] += len(first)
                        if bestv is None or val > bestv:
                            bestv, spans = val, sp
            funcs = [[parse(v, spans)[1] for v in variants[t]] for t in range(7)]
            key = (len(spans), tuple(f[0] if f else None for f in funcs[1:]))
            if key not in groups:
                groups[key] = Template(len(groups), len(spans))
            groups[key].add(spans, funcs)
            self.st['paradigms'] += 1
        self.tps = list(groups.values())
        self.N = max(1, self.st['paradigms'])
        self.st['templates'] = len(self.tps)
        self.cache, self.last = {}, (None, None)

    def bind(self, tp, x):
        """Top-B segmentations of x into tp.k variables."""
        self.st['bind_calls'] += 1
        n, k = len(x), tp.k
        beams = {0: [(0.0, ())]}
        for j in range(k):
            lo, hi, nb = max(1, tp.lo[j] - 2), tp.hi[j] + 2, {}
            for p, lst in beams.items():
                ends = range(p + lo, min(n - (k - j - 1), p + hi) + 1)
                if j == k - 1:
                    ends = [n] if p + lo <= n <= p + hi else []
                for i in ends:
                    v = tp.vscore(j, x[p:i])
                    nb.setdefault(i, []).extend((sc + v, cs + (i,)) for sc, cs in lst)
            beams = {}
            for i, cand in nb.items():
                cand.sort(key=lambda z: (-z[0], z[1]))
                if len(cand) > B:
                    self.st['bind_truncated'] += 1
                beams[i] = cand[:B]
        out = []
        for sc, cs in beams.get(n, []):
            b = (0,) + cs
            out.append((sc, tuple(x[b[i]:b[i + 1]] for i in range(k))))
        return out

    def pool(self, x):
        if x in self.cache:
            self.st['cache_hits'] += 1
            return self.cache[x]
        res = []
        for tp in self.tps:
            pr = math.log(tp.n / self.N)
            res.extend((sc + pr, tp, bd) for sc, bd in self.bind(tp, x))
        res.sort(key=lambda z: (-z[0], z[1].idx, z[2]))
        if len(res) > POOL:
            self.st['pool_truncated'] += 1
        if len(self.cache) >= CACHE:
            self.cache.clear()
        self.cache[x] = res = res[:POOL]
        return res

    def cands(self, x, t, clue):
        if not 1 <= t <= 6:
            raise ValueError('target cell must be 1..6')
        x = nfc(x)
        if clue is not None:
            s, f = clue
            if s == t or not 0 <= s <= 6:
                raise ValueError('clue must name a different cell 0..6')
            clue = (s, nfc(f))
        key = (x, t, clue)
        if self.last[0] == key:
            return self.last[1]
        self.st['requests'] += 1
        agg = {}
        for sc, tp, bd in self.pool(x):
            if clue is not None:
                s, f = clue
                ps = {x: 1.0} if s == 0 else tp.dist(s, bd)
                if f in ps:
                    sc += math.log(ps[f])
                else:
                    sc += MISS
                    self.st['clue_misses'] += 1
            for y, py in tp.dist(t, bd).items():
                self.st['derivations'] += 1
                agg.setdefault(y, []).append(sc + math.log(py))
        out = {y: lse(v) for y, v in agg.items()}
        self.last = (key, out)
        return out

    def propose(self, x, t, clue=None):
        d = self.cands(x, t, clue)
        return sorted(d, key=lambda y: (-d[y], y))[:3]

    def score(self, x, t, clue, y):
        d, y = self.cands(x, t, clue), nfc(y)
        if y in d:
            return (1.0, d[y], 0.0)
        top = sorted(d, key=lambda z: (-d[z], z))[:10]
        dmin = min((edit(y, z) for z in top), default=len(y))
        return (0.0, -1e9, -float(dmin))

    def stats(self):
        return dict(self.st)
