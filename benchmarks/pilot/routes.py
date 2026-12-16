"""Suffix and out-of-fold pooled controls for the edge-profile pilot."""

from collections import Counter, defaultdict
from fractions import Fraction


class Rules:
    """Learn longest-suffix substitutions with up to three context characters."""

    def __init__(self, train):
        votes = defaultdict(lambda: defaultdict(Counter))
        for citation, cells in train:
            for source, forms in enumerate(cells):
                if source and not forms:
                    continue
                word = forms[0] if source else citation
                for target, variants in enumerate(cells):
                    if source == target:
                        continue
                    endings = votes[source, target]
                    for variant in variants:
                        shared = 0
                        for a, b in zip(word, variant):
                            if a != b:
                                break
                            shared += 1
                        for i in range(shared, max(-1, shared - 4), -1):
                            endings[word[i:]][variant[i:]] += 1
        self._rules = {
            edge: {
                ending: min(outputs, key=lambda form: (-outputs[form], form))
                for ending, outputs in endings.items()
            }
            for edge, endings in votes.items()
        }

    def predict(self, x, target, clue=None) -> str:
        """Transfer the citation or the supplied source; copy on no match."""
        if clue is None:
            source, word = 0, x
        else:
            source, word = clue
            if source == target:
                raise ValueError(f"target cell {target} cannot be supplied")
        endings = self._rules.get((source, target), {})
        for i in range(len(word) + 1):
            ending = word[i:]
            if ending in endings:
                return word[:i] + endings[ending]
        return word


_ROUTE_ORDER = ("given", "bare", "citation", "source", "copy")


def _candidates(routes, proposers):
    signatures = {}
    first = {}
    for route_index, route in enumerate(_ROUTE_ORDER):
        for rank, form in enumerate(dict.fromkeys(routes[route])):
            signature = signatures.setdefault(form, [0] * len(_ROUTE_ORDER))
            signature[route_index] = 2 if route_index < 2 and rank else 1
            first.setdefault(form, (route_index, rank))
    for form, signature in signatures.items():
        # A judge's ineligible leader still occupies rank zero. Never
        # truncate its list before recording support for other spellings.
        if any(signature[i] for i in proposers):
            yield form, tuple(signature), first[form]


class Pool:
    """Count correctness by route signature, without retaining spellings."""

    def __init__(self, proposers=_ROUTE_ORDER):
        self._proposers = tuple(_ROUTE_ORDER.index(route) for route in proposers)
        self._trials = Counter()
        self._hits = Counter()
        self._cell_trials = Counter()
        self._cell_hits = Counter()

    def bin_counts(self):
        return dict(signature_bins=len(self._trials), conditional_bins=len(self._cell_trials))

    def observe(self, target, source, routes, accepted):
        """Count each distinct candidate once on an excluded teaching question."""
        accepted = set(accepted)
        for form, signature, _ in _candidates(routes, self._proposers):
            cell = (signature, target, source)
            self._trials[signature] += 1
            self._cell_trials[cell] += 1
            if form in accepted:
                self._hits[signature] += 1
                self._cell_hits[cell] += 1

    def rank(self, target, source, routes) -> list[str]:
        """Rank candidates by smoothed hit rate and protocol tie breaks."""
        def key(candidate):
            form, signature, first = candidate
            cell = (signature, target, source)
            prior = Fraction(self._hits[signature] + 1, self._trials[signature] + 2)
            rate = (self._cell_hits[cell] + 10 * prior) / (self._cell_trials[cell] + 10)
            return -rate, first, form

        return [form for form, _, _ in sorted(_candidates(routes, self._proposers), key=key)]
