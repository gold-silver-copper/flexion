"""Development only: cross proposal inventories and judges on the old four tracks."""
from collections import Counter, defaultdict
import json
import math
import os
from pathlib import Path
import random
import sys
import subprocess

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / 'compatibility'))
sys.path.insert(0, str(HERE.parent / 'pilot'))
from challenges import cases
import joins
import relation
import templates
from clues import SLOTS, TRACKS
from edge_profiles import projections, routes_for, train_pool
from one_question import OPTIONS, TASKS
from pilot import N, SEED, families, split
from route_deletion import REPLAY
from routes import Rules
from sources import CELLS, PINS, load

BINARY = Path('target/release/examples/evidence_census')
GENERATORS = {'templates': templates.Model, 'joins': joins.Model}


def unique(items):
    return list(dict.fromkeys(items))


def inventories(votes, full, proposals, supplied):
    grammar = unique(votes['given' if supplied else 'bare'])
    simple = unique(votes['citation'] + votes['source'] + votes['copy'])
    capped = dict(grammar3=grammar[:3], simple=simple, full3=full[:3], **proposals)
    common = sorted({y for items in capped.values() for y in items})
    return dict(capped, union=common, grammar=grammar, full=full)


def rankings(models, x, t, clue, votes, full):
    proposals = {}
    for name in GENERATORS:
        items = models[name].propose(x, t, clue)
        if len(items) > 3 or items != unique(items) or not all(isinstance(y, str) and y for y in items):
            raise ValueError('invalid proposal list')
        proposals[name] = items
    pools = inventories(votes, full, proposals, clue is not None)
    scores = {}
    for name, model in models.items():
        scores[name] = {}
        for y in pools['union']:
            score = model.score(x, t, clue, y)
            if not score or not all(math.isfinite(v) for v in score):
                raise ValueError('invalid compatibility')
            scores[name][y] = score
    result = {}
    for route, items in pools.items():
        result[route] = items
        if route not in ('full', 'grammar'):
            for judge, values in scores.items():
                result[route + ':' + judge] = sorted(sorted(items), key=values.get, reverse=True)
    # Uncapped and equal-budget reach diagnostics, not additional judges.
    for name, items in proposals.items():
        result['full+' + name] = unique(full + items)
        result['three+' + name] = unique(full[:3] + items)
        result['without-' + name] = sorted({y for route in ('full3', 'grammar3', 'simple', *GENERATORS)
                                           if route != name for y in pools[route]})
    result['full6'] = full[:6]
    return result


def paired(a, b, width):
    if len(a) != 80 * width or len(b) != len(a):
        raise ValueError('incomplete paired cohort')
    d = [int(y) - int(x) for x, y in zip(a, b, strict=True)]
    blocks = [sum(d[i:i+width]) for i in range(0, len(d), width)]
    rng = random.Random(SEED)
    samples = sorted(sum(rng.choices(blocks, k=80)) for _ in range(2000))
    scale = 100 / len(d)
    return dict(fix=d.count(1), loss=d.count(-1), points=sum(d)*scale,
                ci=[samples[49]*scale, samples[1949]*scale],
                net_without_best=sum(d)-max(0, max(blocks)))


def outcomes(items, gold, full):
    correct = set(items) & set(gold)
    return (bool(items) and items[0] in gold, bool(correct),
            len(correct.difference(full)), len(items))


def summarize(answers, roster, table, supplied):
    hits, reach, triples, possible = (defaultdict(list) for _ in range(4))
    work = defaultdict(Counter)
    for x in roster:
        word = defaultdict(dict)
        for s in (SLOTS if supplied else [0]):
            for t in SLOTS:
                if s == t:
                    continue
                lists = answers[x, s, t]
                gold = table[x][t]
                for arm, items in lists.items():
                    hit, available, novel, count = outcomes(items, gold, lists['full'])
                    hits[arm].append(hit)
                    reach[arm].append(available)
                    word[arm][s, t] = hit, available
                    work[arm].update(proposals=count, empty=int(not count), novel=novel,
                                     new_target=int(available and not set(gold).intersection(lists['full'])))
        for ts in TASKS:
            for s in (OPTIONS[ts] if supplied else [0]):
                for arm, decisions in word.items():
                    triples[arm].append(all(decisions[s, t][0] for t in ts))
                    possible[arm].append(all(decisions[s, t][1] for t in ts))
    width, joint = (30, 60) if supplied else (6, 20)
    result = {}
    for arm in hits:
        row = dict(work[arm], hits=sum(hits[arm]), reach=sum(reach[arm]),
                   headroom=sum(reach[arm])-sum(hits[arm]), triples=sum(triples[arm]),
                   joint_reach=sum(possible[arm]), joint_headroom=sum(possible[arm])-sum(triples[arm]),
                   cells_vs_full=paired(hits['full'], hits[arm], width),
                   triples_vs_full=paired(triples['full'], triples[arm], joint))
        if ':' not in arm:
            row['reach_vs_grammar3'] = paired(reach['grammar3'], reach[arm], width)
        else:
            route = arm.split(':')[0]
            if reach[arm] != reach[route]:
                raise ValueError('ranking changed candidate coverage')
            row['cells_vs_original_order'] = paired(hits[route], hits[arm], width)
        result[arm] = row
    for name in GENERATORS:
        result[name]['adds_to_full'] = paired(reach['full'], reach['full+' + name], width)
        result[name]['vs_six'] = paired(reach['full6'], reach['three+' + name], width)
        result[name]['unique_contribution'] = paired(reach['without-' + name], reach['union'], width)
    return result


def evaluate(name, table, keys, roster, groups):
    train = [(x, table[x]) for x in keys]
    models = {arm: constructor(train) for arm, constructor in GENERATORS.items()}
    models['relation'] = relation.Model(train)
    rules = Rules(train)
    full = train_pool(BINARY, table, keys, groups)
    answers = {}
    for x, cells, ranked in projections(BINARY, train, [(x, table[x]) for x in roster]):
        for s in range(7):
            clue = (s, cells[s][0]) if s else None
            for t in SLOTS:
                if t != s:
                    votes = routes_for(rules, ranked, x, t, clue)
                    order = full.rank(t, s, votes)
                    answers[x, s, t] = rankings(models, x, t, clue, votes, order)
    supplied = summarize(answers, roster, table, True)
    if (supplied['full']['hits'], supplied['full']['triples'], supplied['grammar']['triples']) != REPLAY[name]:
        raise ValueError('discovery control drift')
    costs = {key: model.stats() for key, model in models.items()}
    for row in costs.values():
        if not all(k.isascii() and k.isidentifier() and type(v) is int and v >= 0 for k, v in row.items()):
            raise ValueError('invalid structural counters')
    return dict(bare=summarize(answers, roster, table, False), supplied=supplied, costs=costs)


def hostile():
    report = {}
    for name, train, x, t, clue, accepted in cases():
        if name in report or not accepted or x in dict(train) or (clue and clue[0] == t):
            raise ValueError('invalid challenge')
        rules = Rules(train)
        simple = [rules.predict(x, t)]
        if clue:
            simple.extend([rules.predict(x, t, clue), clue[1]])
        models = {key: build(train) for key, build in GENERATORS.items()}
        lists = {key: model.propose(x, t, clue) for key, model in models.items()}
        lists['simple'] = unique(simple)
        payload = [CELLS, [cells for _, cells in train], x, t, clue]
        proc = subprocess.run([BINARY.with_name('lab_challenge')], input=json.dumps(payload).encode(),
                              stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=60, check=True)
        lists['grammar3'] = unique(json.loads(proc.stdout))[:3]
        report[name] = {arm: dict(top=bool(items) and items[0] in accepted,
                                  reach=bool(set(items).intersection(accepted)), size=len(items))
                        for arm, items in lists.items()}
    return report


def run():
    tracks = {}
    for language, names in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name in names:
            print('Discovery:', name, flush=True)
            tracks[name] = evaluate(name, sources[name], teach[name][:N], dev[name], groups[name])
    return tracks


def gates(tracks):
    decisions = {}
    for name in GENERATORS:
        comparisons = {key: track['supplied'][name]['reach_vs_grammar3'] for key, track in tracks.items()}
        wins = {lang for lang, names in TRACKS.items() for key in names
                if comparisons[key]['points'] >= 1 and comparisons[key]['ci'][0] > 0
                and comparisons[key]['net_without_best'] > 0}
        decisions[name] = dict(languages=sorted(wins),
                               advance=len(wins) >= 2 and all(r['points'] >= 0 for r in comparisons.values()))
    return decisions


def render(tracks, out):
    print('## Construction on exposed discovery tracks · no confirmation\n', file=out)
    print('| Track | Clue | Route | Top | Reach | New vs Full | Whole | Whole reach |', file=out)
    print('|---|---|---|---:|---:|---:|---:|---:|', file=out)
    for name, track in tracks.items():
        for mode in ('bare', 'supplied'):
            for arm, row in track[mode].items():
                if ':' not in arm or arm.startswith('union:'):
                    print(f"| {name} | {mode} | {arm} | {row['hits']} | {row['reach']} | "
                          f"{row['new_target']} | {row['triples']} | {row['joint_reach']} |", file=out)
    print('\nUnion order without a judge is lexical, not a predictor. See JSON for every cross.', file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    try:
        controls = hostile()
        tracks = run()
    except Exception as error:
        frame = error.__traceback__
        while frame.tb_next:
            frame = frame.tb_next
        print('Incomplete:', type(error).__name__, Path(frame.tb_frame.f_code.co_filename).name,
              frame.tb_lineno, flush=True)
        raise
    Path('construction.json').write_text(json.dumps(dict(sha=os.environ['GITHUB_SHA'], pins=PINS,
                                                        invented=controls, tracks=tracks, gates=gates(tracks)), indent=2))
    with Path('construction.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('construction.md').read_text(), file=out)
