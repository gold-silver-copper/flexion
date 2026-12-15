"""Measure confidence on the independent pilot; never store a prediction."""
import json
import os
import random
import subprocess
from pathlib import Path

from clues import SLOTS, TRACKS
from pilot import N, SEED, families, order, paired, questions, split
from reach import reliability
from sources import CELLS, PINS, load


def compare(pairs, gold, inputs, expected):
    raw, fitted, differences = [], [], []
    replay = 0
    for (a, b), accepted, (lemma, _, _) in zip(pairs, gold, inputs, strict=True):
        replay += (a[0] if a else lemma) in accepted
        for answer, rows in ((a, raw), (b, fitted)):
            rows.append((answer[1], answer[0] in accepted) if answer else (None, False))
        if bool(a) != bool(b):
            raise ValueError('confidence changed candidate availability')
        if a:
            differences.append((a[1]-raw[-1][1])**2 - (b[1]-fitted[-1][1])**2)
        else:
            differences.append(None)
    if replay != expected:
        raise ValueError(f'default replay drift: {replay} vs {expected}')
    width = len(SLOTS)
    blocks = []
    for i in range(0, len(differences), width):
        valid = [v for v in differences[i:i+width] if v is not None]
        blocks.append((sum(valid), len(valid)))
    rng = random.Random(SEED)
    draws = []
    for _ in range(2000):
        sample = rng.choices(blocks, k=len(blocks))
        size = sum(n for _, n in sample)
        if not size:
            raise ValueError('no joint predictions in family sample')
        draws.append(sum(d for d, _ in sample)/size)
    draws.sort()
    before, after = reliability(raw), reliability(fitted)
    change = paired('fitted vs raw', [h for _, h in raw], [h for _, h in fitted])
    return dict(raw=before, fitted=after, change=change, reduction=before['brier']-after['brier'],
                ci=[draws[49], draws[1949]])


def measure(binary):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name, (_, bare, seeded) in tracks.items():
            print('Calibrating', name, flush=True)
            table, keys, roots = sources[name], teach[name][:N], groups[name]
            ordered = sorted({roots[x] for x in keys}, key=lambda r: order('active-fold', r))
            ids = {root: i for i, root in enumerate(ordered)}
            train = [(ids[roots[x]], table[x]) for x in keys]
            queries, gold = questions(table, dev[name])
            inputs = queries[::4] + queries[1::4]
            proc = subprocess.run([binary], timeout=1800, stderr=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                  input=json.dumps([CELLS, train, inputs]).encode(),
                                  env=dict(FLEXION_THREADS='1', PATH=os.environ['PATH']))
            if proc.returncode:
                raise RuntimeError(f'calibration failed ({proc.returncode})')
            result = json.loads(proc.stdout)
            pairs = result.pop('pairs')
            n = len(gold)
            if n != 480 or len(pairs) != 2*n:
                raise ValueError('incomplete calibration roster')
            result['bare'] = compare(pairs[:n], gold, inputs[:n], bare)
            result['seeded'] = compare(pairs[n:], gold, inputs[n:], seeded)
            yield name, result


def render(tracks, out):
    print('# Cross-fitted headword confidence · Brier reduction (positive is better)', file=out)
    print('| Track | Evidence | Raw | Fitted | Reduction [95% family] | Fix / loss | Gaps |', file=out)
    print('|---|---|---:|---:|---|---|---:|', file=out)
    for name, track in tracks.items():
        for mode in ('bare', 'seeded'):
            r = track[mode]
            lo, hi = r['ci']
            print(f"| {name} | {mode} | {r['raw']['brier']:.5f} | {r['fitted']['brier']:.5f} "
                  f"| {r['reduction']:+.5f} [{lo:+.5f}, {hi:+.5f}] "
                  f"| {r['change']['fix']} / {r['change']['loss']} | {r['raw']['gaps']} |", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = dict(measure(Path('target/release/examples/pilot_calibration')))
    macro = sum(t['bare']['reduction'] for t in tracks.values())/len(tracks)
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks, macro_reduction=macro)
    Path('calibration.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, out)
        print(f'\nMean bare Brier reduction: {macro:+.5f}', file=out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
