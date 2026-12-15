"""Allocate a fixed shared-clue budget across words, not across cells."""
import json
import os
from collections import Counter
from pathlib import Path

from active import folds, replay
from clues import SLOTS, TRACKS
from one_question import TASKS, contrast, evaluate, fit, outcome, words
from pilot import N, families, order, predict, split
from sources import PINS, load

RATES = (25, 50)
SIGNALS = ('confidence', 'disagreement')


def bare_signals(binary, train, roster):
    inputs = [(x, t, []) for x in roster for t in SLOTS]
    result = predict(binary, train, inputs)
    flex = result['flexion']
    return {(x, t): (0 if p is None else p, a != b)
            for (x, t, _), p, a, b in zip(inputs, flex['top_mass'], flex['answers'],
                                          result['suffix']['answers'], strict=True)}


def allocate(lookup, signals):
    if not lookup or len(lookup) % 4:
        raise ValueError('expected complete quarters')
    plans = {x: {'bare': dict.fromkeys(TASKS, 0), 'full': dict(picks)} for x, picks in lookup.items()}
    ties = Counter()
    for ts in TASKS:
        scores = {'confidence': {x: -min(signals[x, t][0] for t in ts) for x in plans},
                  'disagreement': {x: sum(signals[x, t][1] for t in ts) for x in plans}}
        for signal, score in scores.items():
            ranked = sorted(plans, key=lambda x: (-score[x], order('risk', (x, ts))))
            for rate in RATES:
                k = len(ranked)*rate//100
                label = f'{signal}-{rate}'
                cutoff = score[ranked[k]]
                ties[label] += sum(score[x] == cutoff for x in ranked[:k])
                for pos, x in enumerate(ranked):
                    plans[x].setdefault(label, {})[ts] = lookup[x][ts] if pos < k else 0
            for x in plans:
                ask = score[x] > (-0.9 if signal == 'confidence' else 0)
                plans[x].setdefault(signal, {})[ts] = lookup[x][ts] if ask else 0
    return list(plans.items()), ties


def audit(plans, rows, ties):
    metrics = evaluate(plans, rows)
    # Uniform spending is the expectation of mixing the same full and bare answers.
    blocks = {name: [] for name in metrics if name != 'oracle'}
    for (_, plan), (_, word) in zip(plans, words(rows), strict=True):
        for name, policy in plan.items():
            blocks[name].append([all(outcome(word, ts, policy[ts])) for ts in TASKS])
    for rate in RATES:
        p = rate/100
        expected = [[a + p*(b-a) for a, b in zip(before, after, strict=True)]
                    for before, after in zip(blocks['bare'], blocks['full'], strict=True)]
        metrics[f'uniform-{rate}'] = {key: metrics['bare'][key] + p*(metrics['full'][key]-metrics['bare'][key])
                                     for key in ('attempts', 'perfect', 'fix', 'loss', 'rescued', 'broken', 'matching_net')}
        for signal in SIGNALS:
            key = f'{signal}-{rate}'
            metrics[key]['tied_selected'] = ties[key]
            metrics[key]['versus']['uniform'] = contrast(expected, blocks[key])
        a, b = (f'{signal}-{rate}' for signal in SIGNALS)
        metrics[a]['versus'][b] = contrast(blocks[b], blocks[a])
    return metrics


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
            train = [(x, table[x]) for x in keys]
            lookup = {x: select(x)['lookup-100'] for x in dev[name]}
            plans, ties = allocate(lookup, bare_signals(binary, train, dev[name]))
            rows = list(replay(binary, table, train, dev[name], expected))
            yield name, audit(plans, rows, ties)


def render(tracks, out):
    print('# Which words need a clue? · 1,600 scenarios per track', file=out)
    for name, rows in tracks.items():
        print(f'\n## {name}\n', file=out)
        print('| Policy | Asks | Perfect | Rescued | Broken | Cell fixes | Cell losses | Selected in tie |', file=out)
        print('|---|---:|---:|---:|---:|---:|---:|---:|', file=out)
        for label, row in rows.items():
            print(f"| {label} | {row['attempts']:g} | {row['perfect']:g} | {row['rescued']:g} "
                  f"| {row['broken']:g} | {row['fix']:g} | {row['loss']:g} | {row.get('tied_selected', '–')} |", file=out)
        for rate in RATES:
            for signal in SIGNALS:
                stats = rows[f'{signal}-{rate}']['versus']['uniform']
                lo, hi = stats['ci']
                print(f"\n{signal}-{rate} vs uniform: {stats['points']:+.2f} pp [{lo:+.2f}, {hi:+.2f}]", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = dict(measure(Path('target/release/xtask')))
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks)
    Path('risk.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
