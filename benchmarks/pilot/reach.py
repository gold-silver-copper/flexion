"""Separate bare error, candidate availability and single-clue repairability."""
import json
import os
from collections import Counter, defaultdict
from pathlib import Path

from clues import SLOTS, TRACKS, expand
from pilot import N, order, predict, split
from sources import PINS, load


def reliability(rows):
    bins = defaultdict(list)
    fallback = gaps = 0
    for p, hit in rows:
        if p is None:
            gaps += 1
            fallback += hit
            continue
        if not 0 <= p <= 1.000001:
            raise ValueError('invalid candidate mass')
        p = min(1, p)
        bins[min(9, int(p*10))].append((p, hit))
    scored = [r for group in bins.values() for r in group]
    n = len(scored)
    result = dict(n=n, gaps=gaps, fallback_hits=fallback)
    if n:
        result.update(mass=sum(p for p, _ in scored)/n, accuracy=sum(h for _, h in scored)/n,
                      brier=sum((p-h)**2 for p, h in scored)/n,
                      ece=sum(abs(sum(p-h for p, h in group)) for group in bins.values())/n)
    return result


def low_quarter(bare, mass):
    selected, ties = set(), 0
    for t in SLOTS:
        ids = [i for i, (_, target, _) in enumerate(bare) if target == t]
        if not ids or len(ids) % 4:
            raise ValueError('incomplete target quota')
        ids.sort(key=lambda i: (mass[i] or 0, order('reach', (bare[i][0], t))))
        k = len(ids)//4
        selected.update(ids[:k])
        ties += sum((mass[i] or 0) == (mass[ids[k]] or 0) for i in ids[:k])
    return selected, ties


def diagnose(inputs, gold, result):
    flex = result['flexion']
    answers, mass, lower = flex['answers'], flex['top_mass'], flex['bare_alternatives']
    suffix = result['suffix']['answers']
    if len(lower) != len(gold) or any(len(a) != 6*len(gold) for a in (inputs, mass, answers, suffix)):
        raise ValueError('response alignment drift')
    low, ties = low_quarter(inputs[::6], mass[::6])
    counts = defaultdict(Counter)
    calibration = {s: [] for s in ('bare', 'seeded', 'matching', 'different')}
    replay = [0, 0, 0]
    for k, accepted in enumerate(gold):
        i = k*6
        lemma, target, given = inputs[i]
        if given or (mass[i] is None and lower[k]):
            raise ValueError('invalid bare ranking')
        suffix_hit = suffix[i] in accepted
        hit = answers[i] in accepted
        replay[0] += suffix_hit
        replay[1] += hit
        replay[2] += answers[i+1] in accepted
        calibration['bare'].append((mass[i], hit))
        state = ('gap' if mass[i] is None else 'first' if hit else
                 'lower' if any(y in accepted for y in lower[k]) else 'absent')
        clues, successes = set(), set()
        unequal = False
        for j in range(i+1, i+6):
            x, t, evidence = inputs[j]
            (slot, clue), = evidence
            if (x, t) != (lemma, target):
                raise ValueError('clue order drift')
            clues.add(slot)
            kind = 'matching' if clue in accepted else 'different'
            correct = answers[j] in accepted
            calibration[kind].append((mass[j], correct))
            if j == i+1:
                calibration['seeded'].append((mass[j], correct))
            if mass[j] is not None and correct:
                successes.add(slot)
                unequal |= kind == 'different'
        if clues != set(SLOTS) - {target}:
            raise ValueError('incomplete clue set')
        groups = ['all', 'low' if k in low else 'rest', state]
        if state != 'first':
            groups.append('suffix_correct' if suffix_hit else 'suffix_wrong')
        for group in groups:
            row = counts[group]
            row['targets'] += 1
            row[state] += 1
            row['breakable'] += state == 'first' and successes != clues
            row['misses'] += state != 'first'
            row['rescued'] += state != 'first' and bool(successes)
            row['rescued_different'] += state != 'first' and unequal
            row['new'] += state in ('gap', 'absent') and bool(successes)
    return dict(replay=replay, selected_in_tie=ties, groups=counts,
                reliability={s: reliability(rows) for s, rows in calibration.items()})


def measure(binary):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        for name, expected in tracks.items():
            print('Measuring', name, flush=True)
            table = sources[name]
            train = [(x, table[x]) for x in teach[name][:N]]
            inputs, gold = expand(table, dev[name])
            report = diagnose(inputs, gold, predict(binary, train, inputs))
            if len(gold) != 480 or tuple(report['replay']) != expected:
                raise ValueError('pilot replay drift')
            yield name, report


def render(tracks, out):
    print('# Candidate reach and repair · hindsight, not a policy', file=out)
    for name, report in tracks.items():
        print(f"\n## {name} · {report['selected_in_tie']} of 120 selected in cutoff ties\n", file=out)
        print('| Slice | Targets | Misses | Any rescue | Unequal rescue | New candidate rescue | Breakable |', file=out)
        print('|---|---:|---:|---:|---:|---:|---:|', file=out)
        for label, row in report['groups'].items():
            print(f"| {label} | {row['targets']} | {row['misses']} | {row['rescued']} "
                  f"| {row['rescued_different']} | {row['new']} | {row['breakable']} |", file=out)
        print('\n| Evidence | Non-gaps | Gaps | Mass | Accuracy | Brier | ECE |', file=out)
        print('|---|---:|---:|---:|---:|---:|---:|', file=out)
        for label, r in report['reliability'].items():
            values = ' | '.join(f'{r[k]:.4f}' if k in r else '–' for k in ('mass', 'accuracy', 'brier', 'ece'))
            print(f"| {label} | {r['n']} | {r['gaps']} | {values} |", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = dict(measure(Path('target/release/xtask')))
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks)
    Path('reach.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
