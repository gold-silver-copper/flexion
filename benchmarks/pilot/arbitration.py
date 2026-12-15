"""Account for bare suffix gains without treating hindsight as a selector."""
import json
import os
from collections import Counter, defaultdict
from pathlib import Path

from active import folds
from clues import SLOTS, TRACKS
from pilot import N, families, paired, predict, split
from sources import PINS, load

STRATA = ('rerank', 'expand')


def proposals(binary, table, train, held):
    inputs = [(x, t, []) for x in held for t in SLOTS]
    result = predict(binary, [(x, table[x]) for x in train], inputs)
    flex = result['flexion']
    for (x, t, _), first, other, lower in zip(inputs, flex['answers'], result['suffix']['answers'],
                                               flex['bare_alternatives'], strict=True):
        kind = None if first == other else 'rerank' if other in lower else 'expand'
        yield x, t, kind, first, other


def fit(rows, roots, table):
    votes = {key: defaultdict(int) for key in ('global', *STRATA)}
    for x, t, kind, first, other in rows:
        if kind is None:
            continue
        accepted = table[x][t]
        gain = (other in accepted) - (first in accepted)
        for key in ('global', kind):
            votes[key][roots[x]] += gain
    decisions = {}
    for key, counts in votes.items():
        wins = sum(d > 0 for d in counts.values())
        losses = sum(d < 0 for d in counts.values())
        decisions[key] = dict(wins=wins, losses=losses, tied=len(counts)-wins-losses,
                              switch=wins >= 3 and wins > losses)
    return decisions


def compare(name, before, after):
    stats = paired(name, before, after)
    delta = [b-a for a, b in zip(before, after, strict=True)]
    width = len(SLOTS)
    best = max(sum(delta[i:i+width]) for i in range(0, len(delta), width))
    stats['net_without_best'] = sum(delta)-max(0, best)
    return stats


def evaluate(rows, decisions, table):
    hits = defaultdict(list)
    actions = Counter()
    for x, t, kind, first, other in rows:
        accepted = table[x][t]
        a, b = first in accepted, other in accepted
        hits['flexion'].append(a)
        hits['suffix'].append(b)
        hits['union'].append(a or b)
        actions[kind or 'agree'] += 1
        for key in STRATA:
            hits[key].append(b if kind == key else a)
        hits['global'].append(b if decisions['global']['switch'] else a)
        hits['split'].append(b if kind and decisions[kind]['switch'] else a)
    scores = {}
    width = len(SLOTS)
    for name, values in hits.items():
        perfect = sum(all(values[i:i+width]) for i in range(0, len(values), width))
        scores[name] = dict(correct=sum(values), perfect=perfect, versus={
            ref: compare(f'{name} vs {ref}', hits[ref], values)
            for ref in ('flexion', 'suffix') if ref != name})
    for metric in ('fix', 'loss'):
        total = scores['suffix']['versus']['flexion'][metric]
        if total != sum(scores[k]['versus']['flexion'][metric] for k in STRATA):
            raise ValueError('non-additive disagreement partition')
    return dict(scores=scores, actions=actions, training=decisions)


def measure(binary):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name, expected in tracks.items():
            print('Comparing', name, flush=True)
            table, keys, roots = sources[name], teach[name][:N], groups[name]
            decisions = fit((row for train, held in folds(keys, roots)
                             for row in proposals(binary, table, train, held)), roots, table)
            report = evaluate(proposals(binary, table, keys, dev[name]), decisions, table)
            totals = tuple(report['scores'][k]['correct'] for k in ('suffix', 'flexion'))
            if len(dev[name]) != 80 or totals != expected[:2]:
                raise ValueError('pilot replay drift')
            yield name, report


def render(tracks, out):
    print('# Bare disagreement · 480 cells / 80 families per track', file=out)
    print('Union uses hindsight. Fixes and losses relative to bare Flexion.', file=out)
    for name, track in tracks.items():
        print(f'\n## {name}\n', file=out)
        print('| Arm | Correct | Perfect words | Fix | Loss |', file=out)
        print('|---|---:|---:|---:|---:|', file=out)
        for label, row in track['scores'].items():
            c = row['versus'].get('flexion', {})
            print(f"| {label} | {row['correct']} | {row['perfect']} | {c.get('fix', 0)} | {c.get('loss', 0)} |", file=out)
        for ref, stats in track['scores']['split']['versus'].items():
            lo, hi = stats['ci']
            print(f"\nSplit vs {ref}: {stats['points']:+.2f} pp [{lo:+.2f}, {hi:+.2f}]", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = dict(measure(Path('target/release/xtask')))
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks)
    Path('arbitration.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
