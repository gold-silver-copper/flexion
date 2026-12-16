"""Candidate-local analogy by retrieval of observed spelling changes.

The retrieval key is the nonshared middle of a pair, with its edge positions.
A paradigm supports a change once per key, irrespective of how many variants
witness it. A supplied observation narrows retrieval to paradigms exhibiting
its own citation-to-source change, while marginal evidence provides backoff.
"""

from collections import Counter
from math import log1p


def _change(a, b):
    """Cancel shared prefix and suffix, then retain nearby spelling context."""
    left = 0
    limit = min(len(a), len(b))
    while left < limit and a[left] == b[left]:
        left += 1
    a_end, b_end = len(a), len(b)
    while a_end > left and b_end > left and a[a_end - 1] == b[b_end - 1]:
        a_end -= 1
        b_end -= 1
    op = (a[left:a_end], b[left:b_end], left == 0, a_end == len(a))
    return op, a[max(0, left - 2):left], a[a_end:a_end + 2]


def _keys(frame, change):
    op, left, right = change
    yield frame, op, 0, ""
    for size in (1, 2):
        if len(left) >= size:
            yield frame, op, -size, left[-size:]
        if len(right) >= size:
            yield frame, op, size, right[:size]


def _evidence(index, frame, change):
    keys = _keys(frame, change)
    return index.get(next(keys), 0) + 0.25 * sum(index.get(key, 0) for key in keys)


class Model:
    def __init__(self, train):
        self._citation = Counter()
        self._bridge = Counter()
        self._coupled = Counter()
        self._rows = len(train)
        for citation, cells in train:
            # Temporary variant pairing is confined to the teaching paradigm.
            forms = [tuple(dict.fromkeys(cell)) for cell in cells]
            changes = [{form: _change(citation, form) for form in cell} for cell in forms]
            citation_keys = set()
            bridge_keys = set()
            coupled_keys = set()
            for target in range(1, 7):
                for y, direct in changes[target].items():
                    citation_keys.update(_keys(target, direct))
                    for source, observations in enumerate(changes):
                        if source == target:
                            continue
                        pair = (source, target)
                        for spelling, observed in observations.items():
                            bridge = _change(spelling, y)
                            bridge_keys.update(_keys(pair, bridge))
                            coupled_keys.update(_keys((pair, observed[0], 0), direct))
                            coupled_keys.update(_keys((pair, observed[0], 1), bridge))
            self._citation.update(citation_keys)
            self._bridge.update(bridge_keys)
            self._coupled.update(coupled_keys)

    def score(self, x, target, clue, y):
        direct = _change(x, y)
        prior = _evidence(self._citation, target, direct)
        if clue is None:
            return (log1p(prior),)
        source, spelling = clue
        observed = _change(x, spelling)[0]
        bridge = _change(spelling, y)
        pair = (source, target)
        marginal = _evidence(self._bridge, pair, bridge)
        coupled = _evidence(self._coupled, (pair, observed, 0), direct)
        coupled += _evidence(self._coupled, (pair, observed, 1), bridge)
        # Give same-paradigm agreement more weight than marginal agreement;
        # log compression keeps common marginal changes from swamping it.
        return (log1p(prior) + log1p(marginal) + 2 * log1p(coupled),)

    def stats(self):
        return {
            "training_rows": self._rows,
            "citation_keys": len(self._citation),
            "bridge_keys": len(self._bridge),
            "coupled_keys": len(self._coupled),
        }
