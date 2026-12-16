"""Aggregate paired outcomes for one language and one locked teaching draw."""
import random
from collections import Counter
from functools import lru_cache
from itertools import combinations

SLOTS = range(1, 7)
MODELS = ('simple', 'full', 'judge', 'supplied_judge', 'grammar', 'bare',
          'citation', 'relation', 'latent', 'analogy', 'transducer')
CHALLENGERS = ('relation', 'latent', 'analogy', 'transducer')
CONTRASTS = (
    *((model, 'simple') for model in CHALLENGERS),
    ('relation', 'full'), ('full', 'judge'), ('judge', 'simple'),
    ('full', 'supplied_judge'), ('full', 'grammar'), ('relation', 'judge'),
)
# Frozen pilot seed (pilot.py); importing the pilot would pull in data adapters.
SEED = 'flexion-pilot-v1'


def _outcome(ranks, accepted):
    return (bool(set(ranks) & accepted), bool(ranks),
            bool(ranks) and ranks[0] in accepted)


def _complete(cells):
    return tuple(map(all, zip(*cells)))


def _arm(outcomes):
    counts = Counter(outcomes)
    trials = sum(counts.values())
    covered = sum(n for (cover, _, _), n in counts.items() if cover)
    chosen = sum(n for (_, choice, _), n in counts.items() if choice)
    correct = sum(n for (_, _, hit), n in counts.items() if hit)
    return dict(coverage=covered, choice=chosen, correct=correct,
                unavailable=trials-covered, misranked=covered-correct,
                no_choice=trials-chosen)


def _pair(blocks, after, before, interval):
    changes = {key: dict(fix=0, break_=0) for key in
               ('retained', 'gained', 'lost', 'unavailable_both')}
    gains, sizes = [], []
    for word in blocks:
        gain = 0
        for row in word:
            a_cover, _, a = row[after]
            b_cover, _, b = row[before]
            key = ('retained' if a_cover else 'lost') if b_cover else (
                'gained' if a_cover else 'unavailable_both')
            bucket = changes[key]
            bucket['trials'] = bucket.get('trials', 0) + 1
            bucket['fix'] += a and not b
            bucket['break_'] += b and not a
            gain += a - b
        gains.append(gain)
        sizes.append(len(word))
    fix = sum(bucket['fix'] for bucket in changes.values())
    loss = sum(bucket['break_'] for bucket in changes.values())
    for bucket in changes.values():
        bucket['break'] = bucket.pop('break_')
        bucket.setdefault('trials', 0)
    n, net = sum(sizes), fix - loss
    ci, valid_draws = interval(tuple(gains), tuple(sizes)) if n else (None, 0)
    return {'fix': fix, 'break': loss, 'net': net,
            'points': 100 * net / n if n else None, 'ci': ci,
            'lower_bound': ci[0] if ci is not None else None,
            'valid_draws': valid_draws,
            'net_without_best': net-max(0, max(gains, default=0)),
            'coverage': changes}


def _summary(blocks, interval):
    return dict(trials=sum(map(len, blocks)),
                arms={model: _arm(row[model] for word in blocks for row in word)
                      for model in MODELS},
                paired={f'{a}_minus_{b}': _pair(blocks, a, b, interval)
                        for a, b in CONTRASTS})


def grade(roster, table, predictions):
    """Return aggregate results only; an ordered roster is one citation per family.

    `overall` and `sources` summarize unique questions and triples, each split
    into all, matching, and nonmatching. A triple matches if any target accepts
    the supplied spelling. Coverage and choice require all cells of a triple.
    `audit` counts violations of the judge order and shared-inventory laws.
    """
    if not roster or len(set(roster)) != len(roster):
        raise ValueError('expected a nonempty roster of distinct citations')
    kinds = ('unique', 'triples')
    strata = ('all', 'matching', 'nonmatching')
    groups = {s: {kind: {stratum: [[] for _ in roster] for stratum in strata}
                  for kind in kinds} for s in (0, *SLOTS)}
    audit = dict(questions=0, forced_singletons=0, judge_order_violations=0,
                 inventory_violations=dict.fromkeys(CHALLENGERS, 0))

    def add(i, s, kind, matching, row):
        for scope in (0, s):
            group = groups[scope][kind]
            group['all'][i].append(row)
            group['matching' if matching else 'nonmatching'][i].append(row)

    for i, x in enumerate(roster):
        accepted = {t: set(table[x][t]) for t in SLOTS}
        for s in SLOTS:
            clue = table[x][s][0]
            questions, matches = {}, {}
            for t in SLOTS:
                if s == t:
                    continue
                ranks = predictions[x, s, t]
                inventory = set(ranks['simple'])
                audit['questions'] += 1
                audit['forced_singletons'] += len(inventory) == 1
                audit['judge_order_violations'] += tuple(ranks['judge']) != tuple(
                    answer for answer in ranks['full'] if answer in inventory)
                for model in CHALLENGERS:
                    audit['inventory_violations'][model] += set(ranks[model]) != inventory
                questions[t] = {model: _outcome(ranks[model], accepted[t]) for model in MODELS}
                matches[t] = clue in accepted[t]
                add(i, s, 'unique', matches[t], questions[t])
            for targets in combinations(questions, 3):
                row = {model: _complete(questions[t][model] for t in targets) for model in MODELS}
                add(i, s, 'triples', any(matches[t] for t in targets), row)

    rng = random.Random(SEED)
    draws = [rng.choices(range(len(roster)), k=len(roster)) for _ in range(2000)]

    @lru_cache(maxsize=None)
    def interval(gains, sizes):
        # Resample whole families, including those with no questions in a stratum.
        # A draw with no eligible questions has no defined rate difference.
        if len(set(sizes)) == 1:
            n = sum(sizes)
            points = [100 * sum(gains[i] for i in draw) / n for draw in draws]
        else:
            points = []
            for draw in draws:
                n = sum(sizes[i] for i in draw)
                if n:
                    points.append(100 * sum(gains[i] for i in draw) / n)
        points.sort()
        n = len(points)
        # Pilot order statistics: indices 49 and 1949 for 2,000 draws.
        return ([points[(n-1)//40], points[(39*n-1)//40]] if n else None, n)

    def scope(s):
        return {kind: {stratum: _summary(blocks, interval)
                       for stratum, blocks in groups[s][kind].items()} for kind in kinds}

    return dict(families=len(roster), audit=audit, overall=scope(0),
                sources={s: scope(s) for s in SLOTS})
