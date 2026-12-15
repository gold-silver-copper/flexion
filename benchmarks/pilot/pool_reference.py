"""Independent implementation of the pilot's pooled control."""

from collections import Counter, defaultdict
from fractions import Fraction


class _Rules:
    def __init__(self, train):
        votes = defaultdict(Counter)
        for citation, cells in train:
            for source in range(7):
                if source and not cells[source]:
                    continue
                given = cells[source][0] if source else citation
                for target in range(1, 7):
                    if source == target:
                        continue
                    for answer in cells[target]:
                        common = 0
                        for a, b in zip(given, answer):
                            if a != b:
                                break
                            common += 1
                        for cut in range(max(0, common - 3), common + 1):
                            votes[source, target, given[cut:]][answer[cut:]] += 1
        self._rules = {
            key: min(counts, key=lambda suffix: (-counts[suffix], suffix))
            for key, counts in votes.items()
        }

    def apply(self, source, target, form):
        for cut in range(len(form) + 1):
            insert = self._rules.get((source, target, form[cut:]))
            if insert is not None:
                return form[:cut] + insert
        return form


def _questions():
    for source in range(7):
        for target in range(1, 7):
            if source != target:
                yield source, target


def _candidates(rules, citation, given, rankings, source, target):
    supplied = rankings.get((source, target), ()) if source else ()
    bare = rankings.get((0, target), ())
    citation_rule = rules.apply(0, target, citation)
    source_rule = rules.apply(source, target, given) if source else None
    copy = given if source else None
    order = {}
    grammar_ranks = []
    for route in (supplied, bare):
        ranks = {}
        for i, form in enumerate(route):
            ranks.setdefault(form, 2 if i == 0 else 1)
            order.setdefault(form, len(order))
        grammar_ranks.append(ranks)
    for form in (citation_rule, source_rule, copy):
        if form is not None:
            order.setdefault(form, len(order))
    for form, first in order.items():
        signature = (
            grammar_ranks[0].get(form, 0),
            grammar_ranks[1].get(form, 0),
            form == citation_rule,
            form == source_rule,
            form == copy,
        )
        yield form, first, signature


class Reference:
    def __init__(self):
        self._trials = Counter()
        self._hits = Counter()
        self._cell_trials = Counter()
        self._cell_hits = Counter()

    def teach(self, train, examples):
        rules = _Rules(train)
        seen = set()
        for citation, cells, rankings in examples:
            for source, target in _questions():
                key = citation, source, target
                if key in seen or not cells[target] or (source and not cells[source]):
                    continue
                seen.add(key)
                given = cells[source][0] if source else None
                accepted = set(cells[target])
                for form, _, signature in _candidates(
                    rules, citation, given, rankings, source, target
                ):
                    cell = signature, target, source
                    hit = form in accepted
                    self._trials[signature] += 1
                    self._hits[signature] += hit
                    self._cell_trials[cell] += 1
                    self._cell_hits[cell] += hit

    def _rate(self, signature, source, target):
        cell = signature, target, source
        prior = Fraction(self._hits[signature] + 1, self._trials[signature] + 2)
        return (self._cell_hits[cell] + 10 * prior) / (self._cell_trials[cell] + 10)

    def _ranked(self, train, examples, source_only=None):
        rules = _Rules(train)
        for citation, clues, rankings in examples:
            for source, target in _questions():
                if source_only is not None and source not in (0, source_only):
                    continue
                given = clues[source] if source else None
                candidates = _candidates(rules, citation, given, rankings, source, target)
                ranked = sorted(
                    (-self._rate(signature, source, target), first, form)
                    for form, first, signature in candidates
                )
                yield (citation, source, target), ranked

    def predict(self, train, examples, source_only=None):
        return {
            question: [form for _, _, form in ranked]
            for question, ranked in self._ranked(train, examples, source_only)
        }
