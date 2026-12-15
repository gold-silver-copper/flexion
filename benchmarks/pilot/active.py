"""Choose a principal part before observing any development realizations."""
import json
import os
from collections import Counter, defaultdict
from math import fsum, log2
from pathlib import Path

from clues import SLOTS, TRACKS, expand
from pilot import N, families, order, paired, predict, split
from sources import CELLS, PINS, load


def legal(target):
    return [i for i in SLOTS if i != target]


def edit(base, form):
    # Match entropy.rs: trim whole characters but compare offsets in UTF-8 bytes.
    start = 0
    while start < min(len(base), len(form)) and base[start] == form[start]:
        start += 1
    left, right = base[start:], form[start:]
    end = 0
    while end < min(len(left), len(right)) and left[-1-end] == right[-1-end]:
        end += 1
    prefix = len(base[:start].encode())
    tail = len(left[len(left)-end:].encode())
    return tail < prefix, min(prefix, tail), left[:len(left)-end], right[:len(right)-end]


def information(train, roots):
    seen = defaultdict(set)
    rows = []
    for x, cells in train:
        row = {i: edit(x, cells[i][0]) for i in SLOTS}
        for i, change in row.items():
            seen[i, change].add(roots[x])
        rows.append(row)
    classes = {i: [r[i] if len(seen[i, r[i]]) >= 2 else None for r in rows] for i in SLOTS}
    counts = {i: Counter(column) for i, column in classes.items()}
    choices = {}
    n = len(rows)
    for target in SLOTS:
        best, choices[target] = 0.0, 0
        for clue in legal(target):
            joint = Counter(zip(classes[target], classes[clue], strict=True))
            gain = fsum(k * log2(k*n / (counts[target][a]*counts[clue][b]))
                        for (a, b), k in joint.items()) / (n+4)
            if gain > best + 1e-12:
                best, choices[target] = gain, clue
    return choices


def folds(keys, roots):
    groups = sorted({roots[x] for x in keys}, key=lambda r: order('active-fold', r))
    if len(groups) < 3:
        raise ValueError('insufficient training families')
    for i in range(3):
        held = set(groups[i::3])
        yield [x for x in keys if roots[x] not in held], [x for x in keys if roots[x] in held]


def replay(binary, table, train, roster, expected=None):
    inputs, gold = expand(table, roster)
    result = predict(binary, train, inputs)
    answers = result['flexion']['answers']
    if expected is not None:
        series = (result['suffix']['answers'][::6], answers[::6], answers[1::6])
        counts = tuple(sum(y in forms for y, forms in zip(ys, gold, strict=True)) for ys in series)
        if len(gold) != 480 or counts != expected:
            raise ValueError(f'pilot replay drift: {counts}')
    for k, accepted in enumerate(gold):
        start = k * 6
        x, target, _ = inputs[start]
        hits = {0: answers[start] in accepted}
        equal = set()
        for j in range(start+1, start+6):
            (slot, form), = inputs[j][2]
            hits[slot] = answers[j] in accepted
            if form in accepted:
                equal.add(slot)
        if set(hits) != {0, *legal(target)}:
            raise ValueError('illegal action set')
        yield x, target, hits, equal


def improvement(observations):
    totals, local, sizes = Counter(), Counter(), Counter()
    for x, target, hits, _ in observations:
        sizes[target] += 1
        for clue in legal(target):
            delta = hits[clue] - hits[0]
            totals[target, clue] += delta
            local[target, clue, x[-2:]] += delta

    def choose(x, target):
        # Common denominator n * (local sample size + 20) cancels.
        return max(legal(target), key=lambda i: local[target, i, x[-2:]] * sizes[target]
                   + 20 * totals[target, i])
    target_only = {t: max(legal(t), key=lambda i: totals[t, i]) for t in SLOTS}
    return choose, target_only


def compare(before, after):
    # Scores are in fifths of an answer to integrate the uniform policy exactly.
    stats = paired('change', before, after)
    delta = [b-a for a, b in zip(before, after, strict=True)]
    width = len(SLOTS)
    strongest = max(0, max(sum(delta[i:i+width]) for i in range(0, len(delta), width)))
    return dict(points=stats['points']/5, ci=[v/5 for v in stats['ci']],
                fixes=sum(max(d, 0) for d in delta)/5, losses=sum(max(-d, 0) for d in delta)/5,
                net_without_best=(sum(delta)-strongest)/5)


def evaluate(plan, observations):
    scores = defaultdict(list)
    counts = defaultdict(Counter)
    actions = defaultdict(Counter)
    requests = defaultdict(set)
    changed = 0
    for (x, target, choices), (lemma, slot, hits, equal) in zip(plan, observations, strict=True):
        if (x, target) != (lemma, slot):
            raise ValueError('question order drift')
        changed += choices['improvement'] != choices['target_only']
        options = legal(target)
        oracle = max(options, key=hits.get)
        for name, pick in dict(choices, bare=0, uniform=None, oracle=oracle).items():
            if pick:
                requests[name].add((x, pick))
            draws = options if pick is None else [pick] * 5
            scores[name].append(sum(hits[i] for i in draws))
            for i in draws:
                actions[name][i] += 1
                delta = hits[i] - hits[0]
                counts[name]['fix'] += delta > 0
                counts[name]['loss'] += delta < 0
                counts[name]['matching'] += i in equal
                counts[name]['matching_net' if i in equal else 'different_net'] += delta
    report = {}
    for name, values in scores.items():
        refs = ['bare', 'uniform', 'fixed']
        if name in ('improvement', 'target_only'):
            refs.append('information')
        if name == 'improvement':
            refs.append('target_only')
        report[name] = dict(correct=sum(values)/5, actions={i: n/5 for i, n in actions[name].items()},
                            changes={k: v/5 for k, v in counts[name].items()},
                            versus={r: compare(scores[r], values) for r in refs if r != name})
        if name != 'uniform':
            width = len(SLOTS)
            report[name]['distinct_requests'] = len(requests[name])
            report[name]['perfect'] = sum(all(values[i:i+width]) for i in range(0, len(values), width))
    report['improvement']['versus']['target_only']['changed_requests'] = changed
    return report


def measure(binary):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name, expected in tracks.items():
            print('Fitting selectors:', name, flush=True)
            keys, table, roots = teach[name][:N], sources[name], groups[name]
            train = [(x, table[x]) for x in keys]
            info = information(train, roots)
            choose, target_only = improvement(
                row for fit, held in folds(keys, roots)
                for row in replay(binary, table, [(x, table[x]) for x in fit], held))
            plan = [(x, t, dict(fixed=legal(t)[0], information=info[t], target_only=target_only[t],
                                improvement=choose(x, t)))
                    for x in dev[name] for t in SLOTS]
            print('Evaluating:', name, flush=True)
            yield name, evaluate(plan, replay(binary, table, train, dev[name], expected))


def render(tracks, out):
    print('# One question per target · 480 targets per track', file=out)
    print('Uniform is an exact expectation. Oracle uses hindsight. Changes are relative to bare.', file=out)
    for name, track in tracks.items():
        print(f'\n## {name}\n', file=out)
        print('| Policy | Correct | Fix | Loss | Net matching | Net different |', file=out)
        print('|---|---:|---:|---:|---:|---:|', file=out)
        for policy in ('bare', 'uniform', 'fixed', 'information', 'target_only', 'improvement', 'oracle'):
            row = track[policy]
            values = [row['correct']] + [row['changes'].get(k, 0) for k in
                                         ('fix', 'loss', 'matching_net', 'different_net')]
            print('| ' + policy + ' | ' + ' | '.join(f'{v:g}' for v in values) + ' |', file=out)
        audit = track['improvement']['versus']['target_only']
        print(f"\nPersonalization changed {audit['changed_requests']} requests: {audit['fixes']:g} fixes, "
              f"{audit['losses']:g} losses; net without best family {audit['net_without_best']:g}.", file=out)
        for ref, stats in track['improvement']['versus'].items():
            lo, hi = stats['ci']
            print(f"\nImprovement vs {ref}: {stats['points']:+.2f} pp [{lo:+.2f}, {hi:+.2f}]", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = dict(measure(Path('target/release/xtask')))
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, cells=['no request', *CELLS[1:]], tracks=tracks)
    Path('active.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
