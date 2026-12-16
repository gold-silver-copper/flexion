"""A forced-choice probe on the four old discovery tracks, never confirmation."""
from collections import Counter
import json
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'compatibility'))
sys.path.insert(0, str(ROOT / 'pilot'))
from clues import SLOTS, TRACKS
from local_rank import ARMS
from glossary import Incidence, Inverted
from pilot import N, split
from reference import Reference
from routes import Rules
from sources import PINS, load


def preference(scores):
    # Midrank relative to other forms for THIS citation. No comparing raw
    # scores across different citations or breaking ties by row position.
    return [sum(2 * (a > b) + (a == b) for b in scores) - 1 for a in scores]


def tally(matrix, available=None):
    n = len(matrix)
    if not n or any(len(row) != n for row in matrix):
        raise ValueError('expected a nonempty square panel')
    counts = Counter()
    for i, row in enumerate(matrix):
        counts['forward_ties'] += row.count(row[i]) - 1
    for i, column in enumerate(zip(*(preference(row) for row in matrix), strict=True)):
        truth = column[i]
        counts['queries'] += 1
        counts['wins'] += sum(truth > other for other in column)
        counts['ties'] += column.count(truth) - 1
        counts['losses'] += sum(truth < other for other in column)
        counts['excluded'] += truth < max(column)
        counts['tied_top'] += truth == max(column) and column.count(truth) > 1
        counts['unique_top'] += truth == max(column) and column.count(truth) == 1
        if available is not None:
            bucket = 'present' if available[i] else 'absent'
            outcome = 'excluded' if truth < max(column) else 'tied' if column.count(truth) > 1 else 'unique'
            counts[f'{bucket}_{outcome}'] += 1
    if counts['wins'] + counts['ties'] + counts['losses'] != n * (n-1):
        raise ValueError('incomplete pair accounting')
    return counts


def panel(models, check, rules, words, target, forms):
    # Supply the same independent menu to every citation. Only the grader
    # uses the diagonal. A score method gets one string, never the menu.
    result = {}
    for name, model in models.items():
        matrix = [[model.score(x, target, None, y) for y in forms] for x in words]
        if name == 'relation':
            independently = [[check.score(x, target, None, y) for y in forms] for x in words]
            if matrix != independently:
                raise ValueError('reference disagreement')
        result[name] = tally(matrix)
        result[name]['calls'] = len(forms) * len(words)
    generated = [rules.predict(x, target) for x in words]
    result['suffix'] = tally([[int(g == y) for y in forms] for g in generated],
                             [y in generated for y in forms])
    result['suffix']['calls'] = len(generated)
    result['suffix']['observed_missing'] = sum(y not in generated for y in forms)
    result['suffix']['diagonal_misses'] = sum(y != g for y, g in zip(forms, generated, strict=True))
    result['constant'] = tally([[0] * len(forms)] * len(words))
    return result


def evaluate(train, table, roster):
    if len(train) != N or len(roster) != 80:
        raise ValueError('development roster drift')
    models = {name: build(train) for name, build in ARMS.items()}
    check, rules = Reference(train), Rules(train)
    counts = {name: Counter() for name in (*models, 'suffix', 'constant')}
    for start in range(0, 80, 8):
        words = roster[start:start+8]
        seen = set()
        for x in words:
            surfaces = {y for variants in table[x] for y in variants}
            if seen & surfaces:
                raise ValueError('shared form in panel')
            seen.update(surfaces)
        for t in SLOTS:
            forms = [table[x][t][0] for x in words]
            for name, row in panel(models, check, rules, words, t, forms).items():
                counts[name].update(row)
    if counts['constant']['tied_top'] != 480 or counts['constant']['ties'] != 3360:
        raise ValueError('tie control failed')
    return counts


def exact_cost():
    rows = [(x, [[x], [x], [plural]] + [[x] for _ in range(4)])
            for x, plural in [('dava', 'daven'), ('davu', 'daven'), ('meka', 'meken')]]
    direct, indexed = Inverted(rows), Incidence(rows)
    requests = [(t, y) for t in SLOTS for y in ('daven', 'dava', 'meken', 'missing')]
    for t, y in requests:
        if direct.matches(t, y) != indexed.matches(t, y):
            raise ValueError('index disagreement')
    return dict(requests=len(requests), direct_reads=direct.lookups, incidence_reads=indexed.lookups,
                direct_keys=len(direct.index), model_keys=len(indexed.model.index),
                extra_ranges=sum(len(ranges) for _, ranges in indexed.rows))


def run():
    tracks = {}
    for language, names in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        for name in names:
            print('Panel:', name, flush=True)
            table = sources[name]
            train = [(x, table[x]) for x in teach[name][:N]]
            tracks[name] = evaluate(train, table, dev[name])
    return tracks


def render(tracks, costs, out):
    print('## Reverse panels · old development families only', file=out)
    print('Exact membership on invented rows (excludes conflict explanations):', costs, file=out)
    print('Counts below are forced choice, not exact lookup.\n', file=out)
    print('| Track | Arm | Unique top | Tied top | Excluded | Pair wins | Ties | Losses | Forward ties | Calls |', file=out)
    print('|---|---|---:|---:|---:|---:|---:|---:|---:|---:|', file=out)
    for name, arms in tracks.items():
        for arm, row in arms.items():
            keys = ('unique_top', 'tied_top', 'excluded', 'wins', 'ties', 'losses', 'forward_ties', 'calls')
            print(f'| {name} | {arm} | ' + ' | '.join(str(row[k]) for k in keys) + ' |', file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    costs = exact_cost()
    tracks = run()
    Path('reverse.json').write_text(json.dumps(dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks,
                                                  exact=costs)))
    with Path('report.md').open('w') as out:
        render(tracks, costs, out)
        for name, arms in tracks.items():
            suffix = arms['suffix']
            print(f"\n{name}: observed form missing from all suffix predictions in "
                  f"{suffix['observed_missing']}/480; incorrect at true citation in {suffix['diagonal_misses']}/480.", file=out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
