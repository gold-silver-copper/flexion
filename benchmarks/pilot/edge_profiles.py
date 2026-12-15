"""Compare coherent profile products and equal-information controls in memory."""
import json
import os
import random
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

from active import folds
from clues import SLOTS, TRACKS
from one_question import OPTIONS, TASKS
from pilot import N, SEED, families, questions, split
from profiles import Profiles
from routes import Pool, Rules
from sources import CELLS, PINS, load


def projections(binary, train, held):
    # Only the selected observation enters a projection, never the target labels.
    inputs = [(x, [[]] + [[(s, cells[s][0])] for s in SLOTS]) for x, cells in held]
    proc = subprocess.run([binary, '--singles'], timeout=1800,
                          input=json.dumps([CELLS, [cells for _, cells in train], inputs]).encode(),
                          stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                          env=dict(FLEXION_THREADS='1', PATH=os.environ['PATH']))
    if proc.returncode:
        raise RuntimeError(f'projection failed ({proc.returncode})')
    for (x, cells), rows in zip(held, json.loads(proc.stdout), strict=True):
        yield x, cells, align(rows)


def align(rows):
    ranked = {}
    for source, row in zip(range(7), rows, strict=True):
        for t, (cell, answers) in zip((i for i in SLOTS if i != source), row, strict=True):
            if t != cell:
                raise ValueError('projection order drift')
            ranked[source, t] = answers
    return ranked


def routes_for(rules, ranked, x, target, clue):
    routes = dict(bare=ranked[0, target], citation=[rules.predict(x, target)],
                  given=[], source=[], copy=[])
    if clue:
        s, form = clue
        if s == target:
            raise ValueError('revealed target')
        routes.update(given=ranked[s, target], source=[rules.predict(x, target, clue)], copy=[form])
    return routes


def train_pool(binary, table, keys, groups):
    pool = Pool()
    for fit, held in folds(keys, groups):
        train = [(x, table[x]) for x in fit]
        rules = Rules(train)
        cases = [(x, table[x]) for x in held]
        for x, cells, ranked in projections(binary, train, cases):
            for t in SLOTS:
                for s in range(7):
                    if t != s:
                        clue = (s, cells[s][0]) if s else None
                        routes = routes_for(rules, ranked, x, t, clue)
                        pool.observe(t, s, routes, cells[t])
    return pool


def controls(pool, rules, ranked, x, s, clue):
    outputs = {}
    for t in SLOTS:
        if t == s:
            continue
        routes = routes_for(rules, ranked, x, t, clue)
        routes['pool'] = pool.rank(t, s, routes)
        routes['grammar'] = routes.pop('given') if s else routes['bare']
        if not s:
            routes = {k: routes[k] for k in ('grammar', 'citation', 'pool')}
        outputs[t] = routes
    return outputs


def forecast(profiles, outputs, x, targets, clue):
    # Each arm returns a list of coherent alternatives. Within one alternative,
    # variants may vary independently; switching profiles across cells is illegal.
    arms = profiles.propose(x, targets, clue)
    for name in outputs[targets[0]]:
        arms[name] = [tuple(outputs[t][name] for t in targets)]
    return arms


def score(pairs, gold, grammar):
    first = pairs[0] if pairs else ((), (), ())
    hits = tuple(bool(v) and v[0] in accepted for v, accepted in zip(first, gold, strict=True))
    possible = any(all(not accepted.isdisjoint(v) for v, accepted in zip(pair, gold, strict=True))
                   for pair in pairs)
    # Cell-level diagnostics may mix pairs; the joint reach test above never does.
    result = Counter(complete=int(all(hits)), cells=sum(hits), gap=int(not all(first)),
                     reachable=int(possible), proposals=len(pairs))
    for i, (accepted, original) in enumerate(zip(gold, grammar, strict=True)):
        ranked = dict.fromkeys(y for pair in pairs for y in pair[i])
        novel = accepted.difference(original).intersection(ranked)
        result['novel_spellings'] += len(novel)
        result['novel_winners'] += bool(first[i]) and first[i][0] in novel
        result['new_first'] += hits[i] and accepted.isdisjoint(original)
        result['top3_cells'] += not accepted.isdisjoint(tuple(ranked)[:3])
        result['reachable_cells'] += not accepted.isdisjoint(ranked)
    return hits, result


def trial(arms, gold):
    grammar, = arms['grammar']
    scores, hits = {}, {}
    for name, pairs in arms.items():
        hits[name], scores[name] = score(pairs, gold, grammar)
    for name, before in hits.items():
        deltas = [b-a for a, b in zip(before, hits['crossed'], strict=True)]
        scores[name].update(cell_fixes_by_crossed=deltas.count(1), cell_losses_by_crossed=deltas.count(-1))
    scores['crossed']['additional_pairs'] = len(arms['crossed']) - len(arms['restricted'])
    scores['crossed']['expanded_trials'] = int(len(arms['crossed']) > len(arms['restricted']))
    if scores['restricted']['reachable'] > scores['crossed']['reachable']:
        raise ValueError('observed pair lost from unrestricted coverage')
    return scores


def compare(blocks, ref):
    # All scenarios for one family stay together in every draw.
    deltas = [[r['crossed']['complete'] - r[ref]['complete'] for r in block] for block in blocks]
    gains = [sum(ds) for ds in deltas]
    n = sum(map(len, deltas))
    rng = random.Random(SEED)
    draws = sorted(sum(rng.choices(gains, k=len(gains))) for _ in range(2000))
    return dict(fix=sum(ds.count(1) for ds in deltas), loss=sum(ds.count(-1) for ds in deltas),
                points=100*sum(gains)/n, ci=[100*draws[49]/n, 100*draws[1949]/n],
                winning_families=sum(g > 0 for g in gains), losing_families=sum(g < 0 for g in gains),
                net_without_best=sum(gains)-max(0, max(gains)))


def summarize(blocks):
    rows = [r for block in blocks for r in block]
    totals = defaultdict(Counter)
    for r in rows:
        for name, metrics in r.items():
            totals[name].update(metrics)
    extra = sum(r['crossed']['reachable'] and not r['restricted']['reachable'] for r in rows)
    if extra != totals['crossed']['reachable'] - totals['restricted']['reachable']:
        raise ValueError('coverage accounting mismatch')
    refs = ('restricted', 'grammar', 'pool', 'citation')
    if 'source' in totals:
        refs += ('source', 'copy', 'bare')
    return dict(trials=len(rows), totals=totals, extra_reach=extra,
                vs={ref: compare(blocks, ref) for ref in refs})


def evaluate(binary, table, keys, roster, groups, expected):
    if len(roster) != 80 or len(keys) != N:
        raise ValueError('pilot roster drift')
    pool = train_pool(binary, table, keys, groups)
    train = [(x, table[x]) for x in keys]
    profiles, rules = Profiles(train), Rules(train)
    blocks = {'bare': [], 'given': []}
    slices = {'matching': defaultdict(Counter), 'different': defaultdict(Counter)}
    replay = [0, 0, 0]
    cases = [(x, table[x]) for x in roster]
    for x, cells, ranked in projections(binary, train, cases):
        queries, _ = questions(table, [x])
        for t, (_, _, [(s, _)]) in zip(SLOTS, queries[1::4], strict=True):
            replay[0] += rules.predict(x, t) in cells[t]
            for k, source in enumerate((0, s), 1):
                answers = ranked[source, t]
                replay[k] += (answers[0] if answers else x) in cells[t]
        clues = {0: None, **{s: (s, cells[s][0]) for s in SLOTS}}
        control = {s: controls(pool, rules, ranked, x, s, clue) for s, clue in clues.items()}
        word = {'bare': [], 'given': []}
        for ts in TASKS:
            for s in (0, *OPTIONS[ts]):
                arms = forecast(profiles, control[s], x, ts, clues[s])
                gold = tuple(set(cells[t]) for t in ts)
                scores = trial(arms, gold)
                word['given' if s else 'bare'].append(scores)
                if s:
                    match = any(cells[s][0] in v for v in gold)
                    bucket = slices['matching' if match else 'different']
                    for name, values in scores.items():
                        bucket[name].update(values, trials=1)
        for mode, rows in word.items():
            blocks[mode].append(rows)
    if tuple(replay) != expected:
        raise ValueError(f'baseline replay drift: {replay}')
    return dict(replay=replay, slices=slices, **{k: summarize(v) for k, v in blocks.items()})


def measure(binary):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name, expected in tracks.items():
            print('Measuring', name, flush=True)
            yield name, evaluate(binary, sources[name], teach[name][:N], dev[name], groups[name], expected)


def render(tracks, macro, out):
    print('# Edge profile recombination · complete triples', file=out)
    print(f'\nMean one-clue Δ vs restricted: {macro:+.3f} pp\n', file=out)
    print('| Track | Mode | N | Grammar | Pool | Restricted | Crossed | Extra reach | Fix / loss | Δ pp [95%] |', file=out)
    print('|---|---|---:|---:|---:|---:|---:|---:|---|---|', file=out)
    for name, track in tracks.items():
        for mode in ('bare', 'given'):
            row = track[mode]
            counts = ' | '.join(str(row['totals'][k]['complete']) for k in ('grammar', 'pool', 'restricted', 'crossed'))
            d = row['vs']['restricted']
            lo, hi = d['ci']
            print(f"| {name} | {mode} | {row['trials']} | {counts} | {row['extra_reach']} | "
                  f"{d['fix']} / {d['loss']} | {d['points']:+.3f} [{lo:+.3f}, {hi:+.3f}] |", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = dict(measure(Path('target/release/examples/evidence_census')))
    macro = sum(t['given']['vs']['restricted']['points'] for t in tracks.values())/len(tracks)
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks, macro_points=macro)
    Path('profiles.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, macro, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
