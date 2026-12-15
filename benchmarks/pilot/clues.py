"""Exhaust single principal parts on the pilot's fixed development families."""
import json
import os
from pathlib import Path

from pilot import N, PHON, paired, predict, questions, split
from sources import CELLS, PINS, load

# Published correct counts: suffix, bare Flexion, seeded first clue.
TRACKS = {'french': {'Vlexique': (465, 448, 459), PHON: (448, 409, 444)},
          'latin': {'LatInfLexi': (442, 432, 463)},
          'polish': {'PoliMorf': (457, 445, 468)}}
SLOTS = range(1, len(CELLS))


def expand(table, roster):
    queries, gold = questions(table, roster)
    inputs = []
    for bare, first in zip(queries[::4], queries[1::4], strict=True):
        x, target, _ = bare
        inputs.extend([bare, first])
        inputs.extend((x, target, [(i, table[x][i][0])]) for i in SLOTS
                      if i not in (target, first[2][0][0]))
    return inputs, gold


def contribution(name, deltas):
    # Sum five paired differences per target before pilot.paired groups six
    # targets per family. Zero contributions outside this slice stay in scope.
    totals = [sum(row) for row in deltas]
    estimate = paired(name, [0] * len(totals), totals)
    return dict(points=estimate['points'] / 5, ci=[v / 5 for v in estimate['ci']],
                fixes=sum(row.count(1) for row in deltas), losses=sum(row.count(-1) for row in deltas))


def summarize(inputs, gold, flexion, suffix):
    if len(inputs) != len(gold) * 6 or len(inputs) != len(flexion) or len(inputs) != len(suffix):
        raise ValueError('incomplete responses')
    matrix = {f'{i}:{j}': dict(fixes=0, losses=0) for i in SLOTS for j in SLOTS if i != j}
    groups = {}
    slices = {'equal': [], 'unequal': [], 'all': []}
    equal_count = 0
    replay = [0, 0, 0]
    for k, accepted in enumerate(gold):
        start = 6 * k
        _, target, _ = inputs[start]
        if len(set(suffix[start:start+6])) != 1:
            raise ValueError('suffix used a clue')
        base = flexion[start] in accepted
        control = suffix[start] in accepted
        replay[0] += control
        replay[1] += base
        replay[2] += flexion[start+1] in accepted
        key = ('both' if control else 'flexion_only') if base else ('suffix_only' if control else 'neither')
        group = groups.setdefault(key, dict(targets=0, any_correct=0, always_correct=0, any_unequal_correct=0))
        hits, unequal = [], []
        for rows in slices.values():
            rows.append([])
        for j in range(start+1, start+6):
            (slot, clue), = inputs[j][2]
            hit = flexion[j] in accepted
            equal = clue in accepted
            equal_count += equal
            hits.append(hit)
            unequal.append(hit and not equal)
            delta = int(hit) - int(base)
            cell = matrix[f'{slot}:{target}']
            cell['fixes'] += delta == 1
            cell['losses'] += delta == -1
            slices['all'][-1].append(delta)
            slices['equal' if equal else 'unequal'][-1].append(delta)
        group['targets'] += 1
        group['any_correct'] += any(hits)
        group['always_correct'] += all(hits)
        group['any_unequal_correct'] += any(unequal)
    return dict(replay=replay, equal_trials=equal_count, groups=groups, matrix=matrix,
                contributions={name: contribution(name, rows) for name, rows in slices.items()})


def measure(binary):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        for name, expected in tracks.items():
            print('Measuring', name, flush=True)
            table = sources[name]
            inputs, gold = expand(table, dev[name])
            train = [(x, table[x]) for x in teach[name][:N]]
            result = predict(binary, train, inputs)
            row = summarize(inputs, gold, result['flexion']['answers'], result['suffix']['answers'])
            if len(gold) != 480 or tuple(row['replay']) != expected:
                raise ValueError(f'{name}: pilot replay drift {row["replay"]}')
            yield name, row


def render(tracks, out):
    print('# Principal parts · net changes from bare Flexion', file=out)
    labels = ['.'.join(cell.split(';')[-2:]) for cell in CELLS[1:]]
    for name, row in tracks.items():
        print(f'\n## {name} · {row["equal_trials"]}/2400 clues match an answer\n', file=out)
        print('| Clue | Fix | Loss | Contribution (pp) | 95% family interval |', file=out)
        print('|---|---:|---:|---:|---|', file=out)
        for label, stats in row['contributions'].items():
            lo, hi = stats['ci']
            print(f"| {label} | {stats['fixes']} | {stats['losses']} | {stats['points']:+.2f} "
                  f'| [{lo:+.2f}, {hi:+.2f}] |', file=out)
        group = row['groups'].get('suffix_only')
        if group:
            print(f"\nOf {group['targets']} suffix-only wins, Flexion recovers {group['any_correct']} "
                  f"with some clue, {group['any_unequal_correct']} with some unequal clue, "
                  f"and {group['always_correct']} with every clue (hindsight).", file=out)
        print('\nNet correct / 80 · 🟩 gain, 🟥 loss, · unchanged\n', file=out)
        print('| Given ↓ / Target → | ' + ' | '.join(labels) + ' |', file=out)
        print('|---|' + '---:|' * len(labels), file=out)
        for i in SLOTS:
            values = []
            for j in SLOTS:
                if i == j:
                    values.append('—')
                    continue
                cell = row['matrix'][f'{i}:{j}']
                net = cell['fixes'] - cell['losses']
                values.append(('🟩' if net > 0 else '🟥') + f'{net:+}' if net else '·')
            print('| ' + labels[i-1] + ' | ' + ' | '.join(values) + ' |', file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = dict(measure(Path('target/release/xtask')))
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, cells=CELLS, tracks=tracks)
    Path('clues.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
