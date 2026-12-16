"""Pairwise multi-hole relations joined on witness bits.

A pattern alternates literal edits (input, output) with nonempty copied holes,
mined from one teaching pair by recursive longest common substring over NFD
strings (a diacritic change becomes an inserted combining mark). A pair is kept
under every bounded tied alignment. A witness is one teaching row AND one
accepted target variant. Per target t: C citation->target, E citation->source s
(first variant, all row bits), T source->target. Generation applies retrieved
patterns; recognition is membership; a clue joins C, E, T on witness id.
"""
import unicodedata
from functools import partial

DEPTH = 3     # recursion levels per pair: at most 7 holes per pattern
TIE = 2       # tied longest spans explored per level, earliest first
ALIGNS = 6    # distinct alignments kept per teaching pair
SPLITS = 8    # matches of one pattern against one input string
CACHE = 256   # generated relations kept for the current citation
COUNTERS = ('rows', 'witnesses', 'relations', 'anchors', 'patterns', 'records',
            'pairs_aligned', 'ties_truncated', 'aligns_truncated', 'requests',
            'score_calls', 'gen_calls', 'cache_hits', 'cache_resets', 'cached',
            'bucket_lookups', 'match_attempts', 'splits_truncated', 'outputs', 'illformed')
nfd = partial(unicodedata.normalize, 'NFD')
nfc = partial(unicodedata.normalize, 'NFC')


def spans(a, b):
    """Width and start pairs of all longest common substrings, earliest first."""
    best, found = 0, []
    previous = [0] * (len(b) + 1)
    for i in range(1, len(a) + 1):
        current = [0] * (len(b) + 1)
        for j in range(1, len(b) + 1):
            if a[i - 1] == b[j - 1]:
                width = current[j] = previous[j - 1] + 1
                if width > best:
                    best, found = width, [(i - width, j - width)]
                elif width == best:
                    found.append((i - width, j - width))
        previous = current
    return best, found


def anchor(lits):
    """Index key: whole input for literal pairs, else first and last input literal."""
    return (None, lits[0][0]) if len(lits) == 1 else (lits[0][0], lits[-1][0])


def splits(x, ins, limit):
    """Hole tuples h with x == ins[0] h[0] ins[1] ... h[-1] ins[-1], holes nonempty."""
    if len(ins) == 1:
        return ([()] if x == ins[0] else []), False
    out, cut = [], [False]
    if not (x.startswith(ins[0]) and x.endswith(ins[-1])):
        return out, False
    last = len(x) - len(ins[-1])

    def go(m, pos, holes):
        if m == len(ins) - 1:
            if last > pos:
                if len(out) == limit:
                    cut[0] = True
                else:
                    out.append(holes + (x[pos:last],))
            return
        q = x.find(ins[m], pos + 1)
        while q != -1 and q + len(ins[m]) < last and not cut[0]:
            go(m + 1, q + len(ins[m]), holes + (x[pos:q],))
            q = x.find(ins[m], q + 1)

    go(1, len(ins[0]), ())
    return out, cut[0]


class Model:
    def __init__(self, train):
        self.counts = dict.fromkeys(COUNTERS, 0)
        self.counts['rows'] = len(train)
        self.rel = {}        # (t, kind, s) -> anchor -> pattern -> witness mask
        self.context = {}    # (t, k, last k NFD chars of citation) -> row span mask
        forms = [nfc(f) for x, cells in train for f in [x] + [g for v in cells for g in v]]
        self.segments = {c for f in forms for c in f}
        self.marks = {f[i - 1:i + 1] for f in forms for i in range(1, len(f))
                      if unicodedata.combining(f[i])}
        self._memo = {}
        rows = [(nfd(x), [[nfd(f) for f in v] for v in cells]) for x, cells in train]
        for t in range(1, 7):
            offset = 0
            for x, cells in rows:
                variants = cells[t]
                if not variants:
                    continue
                span = ((1 << len(variants)) - 1) << offset
                for k in (1, 2, 3):
                    if len(x) >= k:
                        key = (t, k, x[-k:])
                        self.context[key] = self.context.get(key, 0) | span
                sources = {s: cells[s][0] for s in range(1, 7) if s != t and cells[s]}
                for s, z in sources.items():
                    self._learn((t, 'E', s), x, z, span)
                for y in variants:
                    bit = 1 << offset
                    self._learn((t, 'C', 0), x, y, bit)
                    for s, z in sources.items():
                        self._learn((t, 'T', s), z, y, bit)
                    offset += 1
            self.counts['witnesses'] += offset
        self._memo = None
        self.counts['relations'] = len(self.rel)
        self.counts['anchors'] = sum(len(r) for r in self.rel.values())
        self.counts['patterns'] = sum(len(b) for r in self.rel.values() for b in r.values())
        self._focus, self._cache = None, {}

    def _align(self, a, b, depth):
        """Up to ALIGNS (literal edits, holes) decompositions of the pair a -> b."""
        if depth == 0 or not a or not b:
            return [(((a, b),), ())]
        width, found = spans(a, b)
        if not width:
            return [(((a, b),), ())]
        if len(found) > TIE:
            self.counts['ties_truncated'] += 1
        out = []
        for i, j in found[:TIE]:
            hole = a[i:i + width]
            for left, lh in self._align(a[:i], b[:j], depth - 1):
                for right, rh in self._align(a[i + width:], b[j + width:], depth - 1):
                    item = (left + right, lh + (hole,) + rh)
                    if item in out:
                        continue
                    if len(out) == ALIGNS:
                        self.counts['aligns_truncated'] += 1
                        return out
                    out.append(item)
        return out

    def _learn(self, relation, a, b, mask):
        if (a, b) not in self._memo:
            self.counts['pairs_aligned'] += 1
            self._memo[a, b] = {lits for lits, _ in self._align(a, b, DEPTH)}
        table = self.rel.setdefault(relation, {})
        for lits in self._memo[a, b]:
            bucket = table.setdefault(anchor(lits), {})
            bucket[lits] = bucket.get(lits, 0) | mask
            self.counts['records'] += 1

    def _wellformed(self, y):
        """Nonempty, and every combining mark left after NFC was attested on its base."""
        f = nfc(y)
        return bool(f) and all(not unicodedata.combining(c) or
                               (i and f[i - 1:i + 1] in self.marks) for i, c in enumerate(f))

    def _generate(self, relation, src):
        """Output NFD string -> mask of witnesses whose pattern maps src to it."""
        key = relation + (src,)
        if key in self._cache:
            self.counts['cache_hits'] += 1
            return self._cache[key]
        if len(self._cache) >= CACHE:
            self._cache.clear()
            self.counts['cache_resets'] += 1
        self.counts['gen_calls'] += 1
        table, n, result = self.rel.get(relation, {}), len(src), {}
        keys = [(None, src)] + [(src[:p], src[n - q:]) for p in range(n) for q in range(n - p)]
        for k in keys:
            self.counts['bucket_lookups'] += 1
            for lits, mask in table.get(k, {}).items():
                self.counts['match_attempts'] += 1
                found, cut = splits(src, [i for i, _ in lits], SPLITS)
                self.counts['splits_truncated'] += cut
                for holes in found:
                    y = lits[0][1] + ''.join(h + o for h, (_, o) in zip(holes, lits[1:]))
                    if self._wellformed(y):
                        result[y] = result.get(y, 0) | mask
                    else:
                        self.counts['illformed'] += 1
        self._cache[key] = result
        return result

    def _check(self, x, t, clue):
        if t not in range(1, 7):
            raise ValueError('unknown target')
        if clue is not None:
            if clue[0] == t:
                raise ValueError('target revealed as evidence')
            if clue[0] not in range(1, 7):
                raise ValueError('unknown source')
        x = nfd(x)
        if x != self._focus:
            self._focus = x
            self._cache.clear()
        return x

    def _tiers(self, x, t, clue):
        citation = self._generate((t, 'C', 0), x)
        if clue is None:
            return citation, None, None
        s, z = clue[0], nfd(clue[1])
        observed = self._generate((t, 'E', s), x).get(z, 0)
        return citation, observed, self._generate((t, 'T', s), z)

    def _score(self, x, t, tiers, y):
        # Tiers as in relation.py: C&E&T, C&E, T, C (C repeated without clue),
        # each among citations sharing the last 3, 2, 1 characters, then
        # unrestricted. Last: minus the count of never-attested NFC characters.
        citation, observed, transfer = tiers
        c = citation.get(y, 0)
        if transfer is None:
            masks = (c,) * 4
        else:
            d = transfer.get(y, 0)
            masks = (c & observed & d, c & observed, d, c)
        contexts = [self.context.get((t, k, x[-k:]), 0) for k in (3, 2, 1)]
        result = []
        for mask in masks:
            result.extend((mask & ctx).bit_count() for ctx in contexts)
            result.append(mask.bit_count())
        result.append(-sum(ch not in self.segments for ch in nfc(y)))
        return tuple(result)

    def score(self, x, t, clue, y):
        self.counts['score_calls'] += 1
        x = self._check(x, t, clue)
        return self._score(x, t, self._tiers(x, t, clue), nfd(y))

    def propose(self, x, t, clue=None):
        # Pool keys are distinct nonempty NFD strings, so NFC outputs are distinct.
        self.counts['requests'] += 1
        x = self._check(x, t, clue)
        tiers = self._tiers(x, t, clue)
        pool = set(tiers[0]) | (set(tiers[2]) if tiers[2] is not None else set())
        ranked = sorted(((self._score(x, t, tiers, y), nfc(y)) for y in pool),
                        key=lambda p: (tuple(-v for v in p[0]), p[1]))
        out = [y for _, y in ranked[:3]]
        self.counts['outputs'] += len(out)
        return out

    def stats(self):
        self.counts['cached'] = len(self._cache)
        return dict(self.counts)
