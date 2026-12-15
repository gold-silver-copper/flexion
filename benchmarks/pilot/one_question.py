"""One observation shared across three target cells; aggregate outputs only."""
import json
import os
import random
import subprocess
from collections import Counter
from itertools import combinations
from pathlib import Path

from active import folds, replay
from clues import SLOTS, TRACKS
from pilot import N, SEED, families, order, split
from sources import CELLS, PINS, load

TASKS = tuple(combinations(SLOTS, 3))
OPTIONS = {ts: tuple(i for i in SLOTS if i not in ts) for ts in TASKS}
RATES = (25, 50, 75, 100, 'positive')


def words(rows):
    rows = iter(rows)
    for group in zip(*[rows] * len(SLOTS), strict=True):
        x = group[0][0]
        if [(name, slot) for name, slot, _, _ in group] != [(x, i) for i in SLOTS]:
            raise ValueError('inconsistent word block')
        yield x, {slot: (hits, equal) for _, slot, hits, equal in group}


def outcome(word, targets, clue):
    if clue and clue not in OPTIONS[targets]:
        raise ValueError('requested a target')
    if any(clue not in word[t][0] for t in targets):
        clue = 0
    return tuple(word[t][0][clue] for t in targets)


def fit(rows):
    total, local, sizes = Counter(), Counter(), Counter()
    for x, word in words(rows):
        suffix = x[-2:]
        sizes[suffix] += 1
        for ts in TASKS:
            bare = all(outcome(word, ts, 0))
            for i in OPTIONS[ts]:
                change = all(outcome(word, ts, i)) - bare
                total[ts, i] += change
                local[suffix, ts, i] += change
    n = sum(sizes.values())
    if not n:
        raise ValueError('empty training sample')

    def plan(x):
        result = {'bare': dict.fromkeys(TASKS, 0)}
        for label in ('lookup', 'local'):
            def gain(ts, i):
                # Both denominators are constant over tasks for this word.
                if label == 'lookup':
                    return total[ts, i]
                return n * local[x[-2:], ts, i] + 20 * total[ts, i]

            picks = {ts: max(OPTIONS[ts], key=lambda i: gain(ts, i)) for ts in TASKS}
            ranked = sorted(TASKS, key=lambda ts: (-gain(ts, picks[ts]), order('one-question', ts)))
            for rate in RATES:
                if rate == 'positive':
                    asked = {ts for ts in TASKS if gain(ts, picks[ts]) > 0}
                else:
                    asked = set(ranked[:len(TASKS)*rate//100])
                result[f'{label}-{rate}'] = {ts: picks[ts] if ts in asked else 0 for ts in TASKS}
                if label == 'lookup':
                    result[f'first-{rate}'] = {ts: OPTIONS[ts][0] if ts in asked else 0 for ts in TASKS}
        return result
    return plan


def contrast(before, after):
    blocks = [sum(b)-sum(a) for a, b in zip(before, after, strict=True)]
    rng = random.Random(SEED)
    draws = sorted(sum(rng.choices(blocks, k=len(blocks))) for _ in range(2000))
    scale = 100 / (len(blocks)*len(TASKS))
    return dict(points=sum(blocks)*scale, ci=[draws[49]*scale, draws[1949]*scale],
                net_without_best=sum(blocks)-max(0, max(blocks)))


def evaluate(plans, rows):
    metrics, successes = {}, {}
    for (x, plan), (name, word) in zip(plans, words(rows), strict=True):
        if name != x:
            raise ValueError('roster drift')
        oracle = {ts: max((0, *OPTIONS[ts]), key=lambda i: all(outcome(word, ts, i))) for ts in TASKS}
        for label, policy in dict(plan, oracle=oracle).items():
            counts = metrics.setdefault(label, Counter())
            block = []
            for ts in TASKS:
                clue = policy[ts]
                bare = outcome(word, ts, 0)
                given = outcome(word, ts, clue)
                block.append(all(given))
                counts['attempts'] += bool(clue)
                counts['perfect'] += all(given)
                counts['rescued'] += all(given) and not all(bare)
                counts['broken'] += all(bare) and not all(given)
                for t, a, b in zip(ts, bare, given, strict=True):
                    counts['fix'] += b and not a
                    counts['loss'] += a and not b
                    counts['matching_net'] += (b-a) if clue in word[t][1] else 0
            successes.setdefault(label, []).append(block)
    report = {}
    for label, counts in metrics.items():
        refs = [] if label == 'bare' else ['bare']
        if label.startswith('lookup-'):
            refs.append(label.replace('lookup-', 'first-'))
        if label.startswith('local-') and label != 'local-positive':
            refs.append(label.replace('local-', 'lookup-'))
        net = counts['fix'] - counts['loss']
        report[label] = dict(counts, per_attempt=net/counts['attempts'] if counts['attempts'] else None,
                             versus={r: contrast(successes[r], successes[label]) for r in refs})
    return report


def training_effects(rows, roots):
    """Independent accounting for complete pilot tables, using isolated cell calls."""
    samples = list(words(rows))
    choices = fit(rows)('')['lookup-positive']
    for ts in TASKS:
        bare = [outcome(word, ts, 0) for _, word in samples]
        effects, support = {}, {}
        for i in OPTIONS[ts]:
            pairs = [(a, outcome(word, ts, i)) for a, (_, word) in zip(bare, samples, strict=True)]
            changes = [y-x for a, b in pairs for x, y in zip(a, b, strict=True)]
            effects[str(i)] = [len(samples), sum(not all(a) and all(b) for a, b in pairs),
                               sum(all(a) and not all(b) for a, b in pairs),
                               changes.count(1), changes.count(-1)]
            gains = Counter()
            for (x, _), (a, b) in zip(samples, pairs, strict=True):
                gains[roots[x]] += all(b) - all(a)
            support[str(i)] = [sum(d > 0 for d in gains.values()), sum(d < 0 for d in gains.values()),
                               max(0, max(gains.values()))]
        yield dict(eligible=len(samples), bare=sum(map(all, bare)), effects=effects, support=support,
                   families=len({roots[x] for x, _ in samples}), choice=choices[ts] or None)


def compare_batch(binary):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, _, _ = split(sources, links)
        groups = families(sources, links)
        for name in tracks:
            print('Comparing', name, flush=True)
            table, keys, roots = sources[name], teach[name][:N], groups[name]
            families_in_order = sorted({roots[x] for x in keys}, key=lambda r: order('active-fold', r))
            ids = {root: i for i, root in enumerate(families_in_order)}
            tables = [(ids[roots[x]], table[x]) for x in keys]
            proc = subprocess.run([binary.parent / 'examples/pilot_study'], timeout=1800,
                                  input=json.dumps([CELLS, tables, TASKS]).encode(),
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                  env=dict(FLEXION_THREADS='1', PATH=os.environ['PATH']))
            if proc.returncode:
                raise RuntimeError(f'batched study failed ({proc.returncode})')
            batch = json.loads(proc.stdout)
            rows = [row for train, held in folds(keys, roots)
                    for row in replay(binary, table, [(x, table[x]) for x in train], held)]
            expected = list(training_effects(rows, roots))
            if len(batch) != len(expected):
                raise ValueError('incomplete batch')
            chosen = [r for r in batch if r['choice'] is not None]
            survives = 0
            for r in chosen:
                cell = str(r['choice'])
                _, rescued, broken, _, _ = r['effects'][cell]
                survives += rescued - broken > r['support'][cell][2]
            yield name, dict(requests=len(batch), families=len(ids), recommended=len(chosen),
                             survives_largest=survives,
                             support_differ=sum(a['support'] != b['support'] or a['families'] != b['families']
                                                for a, b in zip(batch, expected)),
                             counts_differ=sum(a['bare'] != b['bare'] or a['eligible'] != b['eligible']
                                               or a['effects'] != b['effects'] for a, b in zip(batch, expected)),
                             choices_differ=sum(a['choice'] != b['choice'] for a, b in zip(batch, expected)))


def measure(binary):
    for language in ('latin', 'polish', 'french'):
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name, expected in TRACKS[language].items():
            print('Fitting', name, flush=True)
            table, keys = sources[name], teach[name][:N]
            select = fit(row for fit_keys, held in folds(keys, groups[name])
                         for row in replay(binary, table, [(x, table[x]) for x in fit_keys], held))
            plans = [(x, select(x)) for x in dev[name]]
            train = [(x, table[x]) for x in keys]
            yield name, evaluate(plans, replay(binary, table, train, dev[name], expected))


def render(tracks, out):
    print('# One clue for three targets · 80 families × 20 scenarios', file=out)
    for name, rows in tracks.items():
        print(f'\n## {name}\n', file=out)
        print('| Policy | Asks | Perfect | Rescued | Broken | Cell fixes | Cell losses |', file=out)
        print('|---|---:|---:|---:|---:|---:|---:|', file=out)
        for label, row in rows.items():
            print(f"| {label} | {row['attempts']} | {row['perfect']} | {row['rescued']} "
                  f"| {row['broken']} | {row['fix']} | {row['loss']} |", file=out)
        for policy, ref in [('lookup-100', 'first-100'), ('local-100', 'lookup-100')]:
            change = rows[policy]['versus'][ref]
            lo, hi = change['ci']
            print(f"\n{policy} vs {ref}: {change['points']:+.2f} pp [{lo:+.2f}, {hi:+.2f}]", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    batch = os.environ.get('STUDY') == 'batch'
    tracks = dict((compare_batch if batch else measure)(Path('target/release/xtask')))
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, cells=CELLS, tracks=tracks)
    Path('batch.json' if batch else 'one-question.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        if batch:
            print('# Batched Rust vs isolated pilot · teaching folds only\n', file=out)
            for name, stats in tracks.items():
                print(f'- {name}: {stats}', file=out)
        else:
            render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
