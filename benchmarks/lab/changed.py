"""A changed caller on frozen discovery arms, plus a small encoding falsifier."""
from collections import Counter
from itertools import combinations
import json
import os
from pathlib import Path

import construct
import influence
import templates
from clues import TRACKS, SLOTS
from edge_profiles import projections
from pilot import N, split
from sources import load, PINS


class RankedWire:
    """Frozen grammar wire: ordering information only, not original probabilities."""
    def __init__(self, x, cells, ranked):
        self.x, self.cells, self.ranked = x, cells, ranked

    def items(self, x, t, clue):
        s = clue[0] if clue else 0
        if x != self.x or (clue and self.cells[s][0] != clue[1]):
            raise ValueError('question absent from wire')
        return construct.unique(self.ranked[s, t])

    def propose(self, x, t, clue):
        return self.items(x, t, clue)[:3]

    def score(self, x, t, clue, y):
        order = self.items(x, t, clue)
        return (1, -order.index(y)) if y in order else (0, 0)


def verify(result, model, x, t, clue):
    expected = {}
    # Reverse the adapter's request order. Do not obtain scores from moves.
    for tag, given in [('without', None), ('with', clue)]:
        order = model.propose(x, t, given)
        scores = [model.score(x, t, given, y) for y in order]
        if len(order) > 3 or len(set(order)) != len(order) or scores != sorted(scores, reverse=True):
            raise ValueError('invalid old-contract ranking')
        if result[tag + '_clue'] != [dict(spelling=y, score=v) for y, v in zip(order, scores, strict=True)]:
            raise ValueError('projection drift')
        expected[tag] = order
    a, b = expected['without'], expected['with']
    if result['top_changed'] != (a[:1] != b[:1]) or set(result['moves']) != set(a + b):
        raise ValueError('incomplete contrast')
    for y, move in result['moves'].items():
        for tag, given in [('without', None), ('with', clue)]:
            order = expected[tag]
            pos = order.index(y) + 1 if y in order else None
            if move[tag + '_rank'] != pos or move[tag + '_score'] != model.score(x, t, given, y):
                raise ValueError('wrong rank or cross-score')
    if influence.report(model, x, t, *clue) != result:
        raise ValueError('state-dependent report')
    return a, b


def grade(model, requests, table):
    totals = Counter()
    before, after = [], []
    for x, t, clue in requests:
        result = influence.report(model, x, t, *clue)
        a, b = verify(result, model, x, t, clue)
        ranks = [next((i for i, y in enumerate(row, 1) if y in table[x][t]), 4) for row in (a, b)]
        i, j = ranks
        before.append(i == 1)
        after.append(j == 1)
        totals.update(up=int(j < i), down=int(j > i), stays_first=int(i == j == 1),
                      top_changed=int(result['top_changed']), proposals=2, scores=2*len(result['moves']),
                      reachable=int(j != 4), with_clue=int(j == 1), without_clue=int(i == 1))
    if len(before) != 2400:
        raise ValueError('incomplete changed application')
    return dict(totals, paired=construct.paired(before, after, 30))


def challenge(name, table, keys, roster):
    train = [(x, table[x]) for x in keys]
    models = {key: build(train) for key, build in construct.GENERATORS.items()}
    results = {}
    for mode in ('actual', 'misleading'):
        cases = [(x, [table[x][0]] + (table[x][1:] if mode == 'actual' else train[i][1][1:]))
                 for i, x in enumerate(roster)]
        if mode == 'misleading' and any(cells[s][0] in table[x][s] for x, cells in cases for s in SLOTS):
            raise ValueError('donor collision')
        rows = list(projections(construct.BINARY, train, cases))
        wires = {x: RankedWire(x, cells, ranked) for x, cells, ranked in rows}
        requests = [(x, t, (s, cells[s][0])) for x, cells, _ in rows for s in SLOTS for t in SLOTS if s != t]
        class Control:
            def propose(self, x, t, clue):
                return wires[x].propose(x, t, clue)

            def score(self, x, t, clue, y):
                return wires[x].score(x, t, clue, y)
        arms = dict(models, grammar=Control())
        results[mode] = {k: grade(m, requests, table) for k, m in arms.items()}
    # Aggregate replay of supplied unique hits from the first construction run.
    expected = {'Vlexique': 2286, 'Vlexique-phon': 2233, 'LatInfLexi': 2320, 'PoliMorf': 2323}
    if results['actual']['grammar']['with_clue'] != expected[name]:
        raise ValueError('wrong supplied grammar roster')
    for k in results['actual']:
        if results['actual'][k]['without_clue'] != results['misleading'][k]['without_clue']:
            raise ValueError('donor changed bare response count')
    return results


def segmentation(x, forms, slices):
    cuts, _ = templates.cut_candidates(x, forms)
    best = None
    for r in range(min(templates.K-1, len(cuts))+1):
        for subset in combinations(cuts, r):
            starts = (0, *subset, len(x))
            spans = tuple(x[a:b] for a, b in zip(starts, starts[1:]))
            score = -templates.GAMMA * len(spans)
            for form in forms:
                value, tokens = templates.parse(form, spans)
                if slices:
                    adjacent = sum(isinstance(a, int) and b == a + 1 for a, b in zip(tokens, tokens[1:]))
                    value += adjacent * templates.BETA
                score += value
            if best is None or score > best[0]:
                best = score, spans
    return best


def encoding_probe():
    report = {}
    for name, train, _, target, _, _ in construct.cases():
        if name != 'c03pair':
            continue
        for mode in ('alone', 'joint'):
            for slices in (False, True):
                counts = Counter()
                for x, cells in train:
                    forms = [cells[target][0]] if mode == 'alone' else [v[0] for v in cells[1:]]
                    _, spans = segmentation(x, forms, slices)
                    tokens = templates.parse(cells[target][0], spans)[1]
                    counts.update(repeated_reference=int(tokens == (0, 0, 1)), spans=len(spans))
                report[mode + ('_slice' if slices else '_original')] = counts
    if len(report) != 4:
        raise ValueError('missing encoding probe')
    return report


def run():
    tracks = {}
    for language, names in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        for name in names:
            print('Checking', name, flush=True)
            tracks[name] = challenge(name, sources[name], teach[name][:N], dev[name])
    return tracks


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    try:
        result = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, encoding=encoding_probe(), tracks=run())
    except Exception as error:
        trace = error.__traceback__
        while trace.tb_next:
            trace = trace.tb_next
        print('Incomplete:', type(error).__name__, Path(trace.tb_frame.f_code.co_filename).name, trace.tb_lineno)
        raise
    Path('changed.json').write_text(json.dumps(result, indent=2))
    with Path('changed.md').open('w') as out:
        print('## Influence · exposed development only · 2,400 decisions per row\n', file=out)
        print('|Track|Source|Model|Bare|With|Fix|Break|Up|Down|', file=out)
        print('|---|---|---|---:|---:|---:|---:|---:|---:|', file=out)
        for track, modes in result['tracks'].items():
            for mode, arms in modes.items():
                for arm, r in arms.items():
                    print(f"|{track}|{mode}|{arm}|{r['without_clue']}|{r['with_clue']}|"
                          f"{r['paired']['fix']}|{r['paired']['loss']}|{r['up']}|{r['down']}|", file=out)
        print('\nEncoding probe:', json.dumps(result['encoding']), file=out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('changed.md').read_text(), file=out)
