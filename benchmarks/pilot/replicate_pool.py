"""Post-result control audit. Restrict the scorer's view to one source at a time."""
import json
import os
import random
import subprocess
from pathlib import Path

from active import folds
from clues import SLOTS, TRACKS
from edge_profiles import controls, projections, routes_for
from one_question import OPTIONS, TASKS
from pilot import N, SEED, families, split
from pool_reference import Reference
from routes import Pool, Rules
from sources import CELLS, PINS, load


def fit_both(binary, table, keys, roots):
    pool, reference = Pool(), Reference()
    excluded = set()
    for fit, held in folds(keys, roots):
        if excluded.intersection(held) or {roots[x] for x in fit} & {roots[x] for x in held}:
            raise ValueError('teaching fold overlap')
        excluded.update(held)
        train = [(x, table[x]) for x in fit]
        rules = Rules(train)
        cases = list(projections(binary, train, [(x, table[x]) for x in held]))
        reference.teach(train, cases)
        for x, cells, ranked in cases:
            for t in SLOTS:
                for s in range(7):
                    if t != s:
                        clue = (s, cells[s][0]) if s else None
                        routes = routes_for(rules, ranked, x, t, clue)
                        pool.observe(t, s, routes, cells[t])
    if excluded != set(keys):
        raise ValueError('incomplete training folds')
    return pool, reference


def isolated(binary, reference, train, source, observations):
    # No development table or target labels in this interface. Each process
    # receives a fixed source slot and a single spelling per query citation.
    inputs = [(x, [[], [(source, form)]]) for x, form in observations]
    proc = subprocess.run([binary, '--source', str(source)], timeout=1800,
                          input=json.dumps([CELLS, [cells for _, cells in train], inputs]).encode(),
                          stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                          env=dict(FLEXION_THREADS='1', PATH=os.environ['PATH']))
    if proc.returncode:
        raise RuntimeError(f'isolated projection failed ({proc.returncode})')
    cases = []
    for (x, form), rows in zip(observations, json.loads(proc.stdout), strict=True):
        ranked = {}
        for s, row in zip((0, source), rows, strict=True):
            for t, (index, answers) in zip((i for i in SLOTS if i != s), row, strict=True):
                if t != index:
                    raise ValueError('isolated cell order drift')
                ranked[s, t] = answers
        cases.append((x, {source: form}, ranked))
    return reference.predict(train, cases, source_only=source)


def paired_blocks(blocks, ref):
    gains = [sum(r['real']-r[ref] for r in word) for word in blocks]
    rng = random.Random(SEED)
    n = sum(map(len, blocks))
    draws = sorted(sum(rng.choices(gains, k=len(gains))) for _ in range(2000))
    return dict(fix=sum(r['real'] and not r[ref] for word in blocks for r in word),
                loss=sum(r[ref] and not r['real'] for word in blocks for r in word),
                net_without_best=sum(gains)-max(0, max(gains)),
                points=100*sum(gains)/n, ci=[100*draws[49]/n, 100*draws[1949]/n])


def summary(rows):
    return dict(trials=len(rows), **{key: sum(r[key] for r in rows) for key in ('real', 'bare', 'grammar', 'foil')})


def evaluate(binary, table, keys, roster, roots):
    if len(keys) != N or len(roster) != 80 or {roots[x] for x in keys} & {roots[x] for x in roster}:
        raise ValueError('invalid roster')
    pool, reference = fit_both(binary, table, keys, roots)
    train = [(x, table[x]) for x in keys]
    rules = Rules(train)
    predicted, grammar, foil = {}, {}, {}
    donors = {x: train[i % len(train)][1] for i, x in enumerate(roster)}
    for x, cells, ranked in projections(binary, train, [(x, table[x]) for x in roster]):
        for s in range(7):
            clue = (s, cells[s][0]) if s else None
            for t, result in controls(pool, rules, ranked, x, s, clue).items():
                predicted[x, s, t] = result['pool']
                grammar[x, s, t] = result['grammar']
    for s in SLOTS:
        real = isolated(binary, reference, train, s, [(x, table[x][s][0]) for x in roster])
        wrong = isolated(binary, reference, train, s, [(x, donors[x][s][0]) for x in roster])
        required = {k for k in predicted if k[1] in (0, s)}
        if set(real) != required or set(wrong) != required:
            raise ValueError('incomplete reference coverage')
        for key in required:
            if real[key] != predicted[key]:
                raise ValueError('independent rank disagreement')
            if not key[1] and wrong[key] != real[key]:
                raise ValueError('bare prediction contaminated by supplied form')
            foil[key] = wrong[key]
    # Grade only after all predictions and ordered-list comparisons are complete.
    blocks, unique = [], []
    for x in roster:
        def hit(source, t, ranks):
            answers = ranks[x, source, t]
            return bool(answers) and answers[0] in table[x][t]
        word = []
        for s in SLOTS:
            for t in SLOTS:
                if t != s:
                    unique.append(dict(real=hit(s, t, predicted), bare=hit(0, t, predicted),
                                       grammar=hit(s, t, grammar), foil=hit(s, t, foil)))
        for ts in TASKS:
            for s in OPTIONS[ts]:
                if donors[x][s][0] == table[x][s][0]:
                    raise ValueError('unrelated response was unchanged')
                word.append(dict(real=all(hit(s, t, predicted) for t in ts),
                                 bare=all(hit(0, t, predicted) for t in ts),
                                 grammar=all(hit(s, t, grammar) for t in ts),
                                 foil=all(hit(s, t, foil) for t in ts),
                                 match=any(table[x][s][0] in table[x][t] for t in ts),
                                 foil_match=any(donors[x][s][0] in table[x][t] for t in ts)))
        blocks.append(word)
    rows = [r for word in blocks for r in word]
    return dict(equal_lists=len(predicted), unique=summary(unique), triples=summary(rows),
                matching=summary([r for r in rows if r['match']]),
                different=summary([r for r in rows if not r['match']]),
                neither=summary([r for r in rows if not r['match'] and not r['foil_match']]),
                paired={ref: paired_blocks(blocks, ref) for ref in ('grammar', 'bare', 'foil')})


def measure(binary):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name in tracks:
            print('Replicating', name, flush=True)
            yield name, evaluate(binary, sources[name], teach[name][:N], dev[name], groups[name])


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = dict(measure(Path('target/release/examples/evidence_census')))
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks)
    Path('replication.json').write_text(json.dumps(report, indent=2))
    with Path('replication.md').open('w') as out:
        print('# Source-isolated selector replication · 80 families per track\n', file=out)
        print('| Track | Equal lists | Correct unique /2400 | Real /4800 | Bare | Grammar | Foil | Neither matches: real / foil / n |', file=out)
        print('|---|---:|---:|---:|---:|---:|---:|---:|', file=out)
        for name, track in tracks.items():
            t, m = track['triples'], track['neither']
            print(f"| {name} | {track['equal_lists']} | {track['unique']['real']} | {t['real']} | "
                  f"{t['bare']} | {t['grammar']} | {t['foil']} | {m['real']} / {m['foil']} / {m['trials']} |", file=out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('replication.md').read_text(), file=out)
