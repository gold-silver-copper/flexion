"""Candidate-local mixture of conditionally independent paradigm cells.

One latent variable is shared by all cells of a teaching lemma. Accepted
variants divide that cell's evidence, rather than adding independent lemmas.
The emissions describe observed string pairs; they are not rewrite actions.
"""

from collections import Counter
from difflib import SequenceMatcher
from math import exp, log, sqrt


# The first two views describe the citation; the other six observe its
# relation to one cell. Temper the citation views to avoid spelling memorization.
_WEIGHTS = (0.5, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0)


def _affix(text):
    return tuple(text[:i] for i in range(1, 4))


def _edit(x, y):
    if x == y:
        return ((0,),)
    # Canonical retained anchor; SequenceMatcher breaks equal-length ties
    # by earliest citation position, then earliest realization position.
    i, j, n = SequenceMatcher(None, x, y, autojunk=False).find_longest_match()
    left, right = x[:i], x[i + n:]
    before, after = y[:j], y[j + n:]
    shape = (1, bool(n), min(len(left), 4), min(len(right), 4),
             min(len(before), 4), min(len(after), 4))
    return (shape, (before, after), (left, right))


def _edges(path):
    return tuple(path[:i] for i in range(1, len(path) + 1))


def _logsumexp(values):
    peak = max(values)
    return peak + log(sum(exp(value - peak) for value in values))


class _View:
    def __init__(self, rows):
        self.counts = Counter()
        children = {}
        for row in rows:
            if not row:
                continue
            weight = 1 / len(row)
            self.counts[()] += 1
            for path in row:
                for edge in _edges(path):
                    self.counts[edge] += weight
                    children.setdefault(edge[:-1], set()).add(edge[-1])
        self.fanout = {node: len(options) for node, options in children.items()}
        self.rates = {}
        for edge in self.counts:
            if edge:
                self.rates[edge] = self._base(edge)

    def _base(self, edge):
        parent = edge[:-1]
        # Allocate a separate escape bucket at each node. At scoring time
        # all unseen outcomes of a node map to that bucket.
        count = self.counts.get(edge, 0)
        return ((count + (0.25 if count else 0.5)) /
                (self.counts.get(parent, 0) + 0.25 * self.fanout.get(parent, 0) + 0.5))

    def observe(self, path, classes):
        """Background log likelihood and class log likelihood ratios."""
        base = 0.0
        ratios = [0.0] * len(classes)
        for edge in _edges(path):
            rate = self.rates.get(edge)
            if rate is None:
                rate = self._base(edge)
            base += log(rate)
            # A class shrinks to the population at each node, including
            # after conditioning on the broad edit shape.
            parent = edge[:-1]
            for k, counts in enumerate(classes):
                mass = counts.get(parent, 0.0)
                if mass:
                    ratios[k] += log((counts.get(edge, 0.0) / rate + 4.0) / (mass + 4.0))
            if edge not in self.rates:
                break
        return base, ratios


def _distance(row, seed):
    distance = 0.0
    for a, b in zip(row[2:], seed[2:]):
        if not a or not b:
            continue
        if any(path in b for path in a):
            continue
        distance += 0.5 if any(p[0] == q[0] for p in a for q in b) else 1.0
    return distance


def _seeds(rows, views):
    if not rows:
        return []
    # Density-weighted farthest-first: cover distinct recurrent edit bundles
    # before spending classes on isolated edit outliers.
    support = [1.0 + sum(max((log(1 + views[v].counts[p]) for p in paths),
                             default=0.0)
                         for v, paths in enumerate(row) if v >= 2)
               for row in rows]
    chosen = [max(range(len(rows)), key=support.__getitem__)]
    nearest = [_distance(row, rows[chosen[0]]) for row in rows]
    limit = min(12, max(1, int(sqrt(len(rows)) + 0.5)))
    while len(chosen) < limit:
        i = max(range(len(rows)), key=lambda j: nearest[j] * support[j])
        if nearest[i] == 0:
            break
        chosen.append(i)
        nearest = [min(d, _distance(row, rows[i])) for d, row in zip(nearest, rows)]
    return [rows[i] for i in chosen]


class Model:
    def __init__(self, train):
        # Sort both levels so input order and duplicate spellings carry no evidence.
        encoded = []
        variants = 0
        for x, cells in train:
            targets = [tuple(sorted({_edit(x, y) for y in cell})) for cell in cells[1:7]]
            variants += sum(map(len, targets))
            encoded.append(((_affix(x),), (_affix(x[::-1]),), *targets))
        rows = sorted(encoded)
        self._rows = len(rows)
        self._variants = variants
        self._views = [_View([row[v] for row in rows]) for v in range(8)]
        seeds = _seeds(rows, self._views)
        self._k = max(1, len(seeds))
        self._iterations = 0
        if not rows:
            self._fit([], [])
            return

        # Fractional complete-data likelihood within each accepted-variant set.
        # A row still has one posterior distribution, regardless of variant count.
        post = [self._softmax([-2.0 * _distance(row, seed) for seed in seeds])
                for row in rows]
        indexed = [[tuple(_edges(path) for path in paths) for paths in row] for row in rows]
        for self._iterations in range(1, 21):
            self._fit(indexed, post)
            likelihoods = [{p: view.observe(p, self._tables[v])[1]
                            for p in {p for row in rows for p in row[v]}}
                           for v, view in enumerate(self._views)]
            updated = []
            for row in rows:
                logs = list(self._priors)
                for v, paths in enumerate(row):
                    if not paths:
                        continue
                    weight = _WEIGHTS[v] / len(paths)
                    for path in paths:
                        for k, ratio in enumerate(likelihoods[v][path]):
                            logs[k] += weight * ratio
                updated.append(self._softmax(logs))
            error = max(abs(a - b) for row, new in zip(post, updated)
                        for a, b in zip(row, new))
            post = updated
            if error < 0.0005:
                break
        self._fit(indexed, post)

    @staticmethod
    def _softmax(logs):
        peak = max(logs)
        values = [exp(value - peak) for value in logs]
        total = sum(values)
        return [value / total for value in values]

    def _fit(self, indexed, post):
        self._tables = [[Counter() for _ in range(self._k)] for _ in self._views]
        sizes = [1.0] * self._k
        for row, responsibilities in zip(indexed, post):
            for k, responsibility in enumerate(responsibilities):
                sizes[k] += responsibility
                for v, paths in enumerate(row):
                    if not paths:
                        continue
                    counts = self._tables[v][k]
                    counts[()] += responsibility
                    weight = responsibility / len(paths)
                    for path in paths:
                        for edge in path:
                            counts[edge] += weight
        total = sum(sizes)
        self._priors = [log(size / total) for size in sizes]

    def score(self, x, target, clue, y):
        logs = list(self._priors)
        evidence = [(0, _affix(x)), (1, _affix(x[::-1]))]
        if clue is not None and clue[0] != 0:
            source, spelling = clue
            evidence.append((source + 1, _edit(x, spelling)))
        for v, path in evidence:
            _, ratios = self._views[v].observe(path, self._tables[v])
            for k, ratio in enumerate(ratios):
                logs[k] += _WEIGHTS[v] * ratio
        v = target + 1
        base, ratios = self._views[v].observe(_edit(x, y), self._tables[v])
        return (base + _logsumexp([a + b for a, b in zip(logs, ratios)])
                - _logsumexp(logs),)

    def stats(self):
        return {
            "training_lemmas": self._rows,
            "target_variant_events": self._variants,
            "latent_classes": self._k,
            "emission_views": len(self._views),
            "fit_iterations": self._iterations,
            "background_edges": sum(len(view.rates) for view in self._views),
            "class_count_nodes": sum(len(counts) for table in self._tables for counts in table),
        }
