"""Candidate-local edit transducer with learned cross-cell transition odds."""

from collections import Counter, defaultdict
from functools import lru_cache
from math import log
from unicodedata import normalize


def _text(s):
    return normalize("NFC", s.lower())


def _alignment(x, y):
    """Canonical minimum-edit alignment, with equal edge runs anchored first.

    Return a path signature, contextual block transitions and elementary
    transitions. Copies are implicit: they delimit blocks but do not count
    as evidence proportional to the length of the stem.
    """
    m, n = len(x), len(y)
    left = 0
    while left < min(m, n) and x[left] == y[left]:
        left += 1
    right = 0
    while right < min(m, n) - left and x[m - 1 - right] == y[n - 1 - right]:
        right += 1
    a, b = x[left:m - right], y[left:n - right]
    p, q = len(a), len(b)
    distance = [[0] * (q + 1) for _ in range(p + 1)]
    for i in range(p, -1, -1):
        distance[i][q] = p - i
    for j in range(q, -1, -1):
        distance[p][j] = q - j
    for i in range(p - 1, -1, -1):
        row, below = distance[i], distance[i + 1]
        for j in range(q - 1, -1, -1):
            row[j] = min(below[j + 1] + (a[i] != b[j]), below[j] + 1, row[j + 1] + 1)

    blocks, atoms = [], []
    i = j = 0
    start_i = start_j = 0
    while i < p or j < q:
        if i < p and j < q and a[i] == b[j]:
            if (i, j) != (start_i, start_j):
                blocks.append((start_i, start_j, i, j))
            i += 1
            j += 1
            start_i, start_j = i, j
            continue
        d = distance[i][j]
        if i < p and j < q and d == 1 + distance[i + 1][j + 1]:
            atoms.append((a[i], b[j]))
            i += 1
            j += 1
        elif i < p and d == 1 + distance[i + 1][j]:
            atoms.append((a[i], ""))
            i += 1
        else:
            atoms.append(("", b[j]))
            j += 1
    if (i, j) != (start_i, start_j):
        blocks.append((start_i, start_j, i, j))

    events = []
    for i, j, k, l in blocks:
        start, stop = left + i, left + k
        anchor = (start == 0, stop == m)
        context = (x[start - 1:start] if start else "", x[stop:stop + 1])
        events.append((anchor, a[i:k], b[j:l], context))
    return tuple(e[:3] for e in events), tuple(events), tuple(atoms)


class _Counts:
    def __init__(self):
        self.totals = Counter()
        self.pairs = Counter()

    def add(self, condition, outcome, weight):
        self.totals[condition] += weight
        self.pairs[condition, outcome] += weight

    def backoff(self, condition, outcome, prior, mass):
        return (self.pairs[condition, outcome] + mass * prior) / (self.totals[condition] + mass)


class _Edge:
    """Hierarchical evidence on a directed edge of the paradigm."""

    def __init__(self):
        self.paths = _Counts()
        self.blocks = _Counts()
        self.atoms = _Counts()

    def add(self, x, path, weight):
        sig, events, atoms = path
        self.paths.add(None, sig, weight)
        for context in (x[-2:], x[-1:]):
            # Keep orders separate for inputs shorter than two characters.
            if context == x[-1:]:
                break
            self.paths.add((2, context), sig, weight)
        self.paths.add((1, x[-1:]), sig, weight)
        for anchor, old, new, context in events:
            self.blocks.add((anchor, old), new, weight)
            self.blocks.add((anchor, old, context), new, weight)
        for old, new in atoms:
            self.atoms.add(old, new, weight)

    def path_probability(self, x, sig):
        prior = self.paths.backoff(None, sig, 0.01, 5.0)
        prior = self.paths.backoff((1, x[-1:]), sig, prior, 8.0)
        return self.paths.backoff((2, x[-2:]), sig, prior, 4.0)

    def score(self, x, path):
        sig, events, atoms = path
        result = 0.65 * log(self.path_probability(x, sig))
        if events:
            block_score = 0.0
            for anchor, old, new, context in events:
                prior = self.blocks.backoff((anchor, old), new, 0.01, 4.0)
                block_score += log(self.blocks.backoff((anchor, old, context), new, prior, 4.0))
            result += 0.55 * block_score / len(events)
        if atoms:
            result += 0.30 * sum(log(self.atoms.backoff(old, new, 0.01, 5.0)) for old, new in atoms) / len(atoms)
        # Copy is a path like any other, not a free sequence of zero-cost edits.
        # Center the event terms against the cost of starting a non-copy path.
        return result + (1.1 if events else 0.0) - 0.09 * len(atoms)


class Model:
    def __init__(self, train):
        self._edges = defaultdict(_Edge)
        self._couplings = defaultdict(_Counts)
        self._regions = defaultdict(_Counts)
        self._rows = len(train)
        # Cache shared citation paths and direct paths within a fit, not rows.
        self._path = lru_cache(maxsize=4096)(_alignment)
        for citation, cells in train:
            x = _text(citation)
            values = [(x,)] + [tuple(sorted({_text(y) for y in cell})) for cell in cells[1:]]
            paths = {y: self._path(x, y) for cell in values[1:] for y in cell}
            for target in range(1, 7):
                if not values[target]:
                    continue
                for source in range(7):
                    if source == target or not values[source]:
                        continue
                    edge = self._edges[source, target]
                    weight = 1.0 / (len(values[source]) * len(values[target]))
                    for z in values[source]:
                        for y in values[target]:
                            edge.add(z, paths[y] if source == 0 else self._path(z, y), weight)
                            if source:
                                self._couplings[source, target].add(paths[z][0], paths[y][0], weight)
                                for condition, outcome in self._regional(paths[z], paths[y]):
                                    self._regions[source, target].add(condition, outcome, weight)
        self._path.cache_clear()

    @staticmethod
    def _regional(source_path, target_path):
        # Compare edits on the same side of the citation, even when the
        # rest of either path differs (e.g. a stem change plus an affix).
        sig = source_path[0]
        for anchor, old, new in target_path[0]:
            clue = tuple((a, u, v) for a, u, v in sig if a == anchor or (old and u == old))
            if clue:
                yield (anchor, old, clue), new

    def score(self, x, target, clue, y):
        x, y = _text(x), _text(y)
        path = self._path(x, y)
        edge = self._edges.get((0, target))
        if edge is None:
            return (0.0,)
        result = edge.score(x, path)
        if clue is not None:
            source, z = clue
            key = source, target
            direct = self._edges.get(key) if source else None
            if direct is not None:
                z = _text(z)
                source_path = self._path(x, z)
                sig = path[0]
                # Empirical Bayes log density ratio: the independent model
                # supplies negative (shuffled-paradigm) evidence implicitly.
                prior = edge.path_probability(x, sig)
                linked = self._couplings[key].backoff(source_path[0], sig, prior, 5.0)
                result += 0.85 * log(linked / prior)
                regional = []
                for condition, new in self._regional(source_path, path):
                    anchor, old, _ = condition
                    prior = edge.blocks.backoff((anchor, old), new, 0.01, 4.0)
                    linked = self._regions[key].backoff(condition, new, prior, 6.0)
                    regional.append(log(linked / prior))
                if regional:
                    result += 0.35 * sum(regional) / len(regional)
                result += 0.60 * direct.score(z, self._path(z, y))
        return (result,)

    def stats(self):
        return {
            "teaching_rows": self._rows,
            "directed_edges": len(self._edges),
            "path_transitions": sum(len(e.paths.pairs) for e in self._edges.values()),
            "block_transitions": sum(len(e.blocks.pairs) for e in self._edges.values()),
            "character_transitions": sum(len(e.atoms.pairs) for e in self._edges.values()),
            "coupling_transitions": sum(len(c.pairs) for c in self._couplings.values()),
            "regional_transitions": sum(len(c.pairs) for c in self._regions.values()),
        }
