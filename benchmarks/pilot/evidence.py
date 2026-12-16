"""Bounded observation census. Only aggregate counters leave the runner."""
import json
import os
import subprocess
from collections import Counter, defaultdict
from itertools import combinations, permutations
from pathlib import Path

from clues import SLOTS, TRACKS
from pilot import N, split
from sources import CELLS, PINS, load


def histories(actions):
    return tuple(h for k in range(4) for h in permutations(actions, k))


TRIPLES = tuple(combinations(SLOTS, 3))
ALL = histories(SLOTS)


def separators(hypotheses, sources):
    """Exact deterministic target separation. Last column is the target."""
    edges = {frozenset(i for i in sources if a[i] != b[i])
             for a, b in combinations(hypotheses, 2) if a[-1] != b[-1]}
    solutions = []
    for k in range(len(sources)+1):
        for subset in combinations(sources, k):
            if all(edge.intersection(subset) for edge in edges):
                solutions.append(subset)
        if solutions:
            break
    return solutions


def quotient(actions, outputs):
    """Tree minimization for one word, task and observer, not across words."""
    classes, ids, menus = {}, {}, set()
    for h in reversed(histories(actions)):
        next_actions = tuple(i for i in actions if i not in h)
        menus.add((outputs[h], next_actions))
        signature = outputs[h], tuple((i, classes[h+(i,)]) for i in next_actions)
        classes[h] = ids.setdefault(signature, len(ids))
    return classes, len(menus)


def distinguish(actions, outputs):
    classes, menus = quotient(actions, outputs)
    count = Counter(current=len(set(outputs.values())), menu=menus, future=len(set(classes.values())))
    for subset in (*combinations(actions, 2), tuple(actions)):
        orders = tuple(permutations(subset))
        count['order_sets'] += len({outputs[h] for h in orders}) > 1
        count['hidden_order_sets'] += any(outputs[a] == outputs[b] and classes[a] != classes[b]
                                          for a, b in combinations(orders, 2))
    for i in actions:
        if outputs[i,] == outputs[()]:
            count['silent_singletons'] += 1
            remaining = [j for j in actions if j != i]
            count['delayed_singletons'] += any(outputs[tail] != outputs[(i,)+tail]
                                               for tail in histories(remaining))
    return count


def scenario(actions, first, full, hits, ranked, matches):
    count = Counter(tasks=1, histories=len(hits))
    for label, outputs in [('first', first), ('full', full)]:
        for key, n in distinguish(actions, outputs).items():
            count[f'{label}_{key}'] += n
    ok = {h: all(bits) for h, bits in hits.items()}
    shortest = min((len(h) for h in hits if ok[h]), default='never')
    count[f'min_{shortest}'] += 1
    # A robust source set must work in every ordering, not just a lucky one.
    robust = {h: all(ok[p] for p in permutations(h)) for h in hits if h == tuple(sorted(h))}
    size = min((len(h) for h in robust if robust[h]), default='never')
    count[f'robust_{size}'] += 1
    count['broken_from_bare'] += ok[()] and not all(ok.values())
    count['pair_only'] += not ok[()] and any(ok[h] and not ok[h[:1]] and not ok[h[1:]]
                                              for h in hits if len(h) == 2)
    count['rescued_without_match'] += not ok[()] and any(ok[h] and not matches[h] for h in hits)
    count['new_first'] += any(any(hit and not proposed for hit, proposed in zip(bits, ranked[()], strict=True))
                              for bits in hits.values())
    for h in hits:
        if not h:
            continue
        before = h[:-1]
        count['break_edges'] += ok[before] and not ok[h]
        count['rescue_edges'] += not ok[before] and ok[h]
        for a, b, was, now in zip(hits[before], hits[h], ranked[before], ranked[h], strict=True):
            count['absent_to_first'] += not was and b
            count['lower_to_first'] += was and not a and b
            count['first_to_absent'] += a and not now
            count['first_to_lower'] += a and not b and now
    return count, robust


def summarize(table, roster, responses, expected):
    total, families = Counter(), Counter()
    fixed = defaultdict(Counter)
    for x, rows in zip(roster, responses, strict=True):
        cells = table[x]
        indexed = {h: dict(zip((i for i in SLOTS if i not in h), row, strict=True))
                   for h, row in zip(ALL, rows, strict=True)}
        word = Counter()
        for i, (_, variants) in indexed[()].items():
            word['bare_cells'] += (variants[0] if variants else x) in cells[i]
        for ts in TRIPLES:
            actions = tuple(i for i in SLOTS if i not in ts)
            first, full, hits, ranked, matches = {}, {}, {}, {}, {}
            for h in histories(actions):
                ids, lists = zip(*(indexed[h][i] for i in ts), strict=True)
                first[h] = tuple(v[0] if v else None for v in lists)
                full[h] = ids
                hits[h] = tuple(y in cells[i] for y, i in zip(first[h], ts, strict=True))
                ranked[h] = tuple(not set(v).isdisjoint(cells[i]) for v, i in zip(lists, ts, strict=True))
                matches[h] = any(cells[j][0] in cells[i] for i in ts for j in h)
            count, robust = scenario(actions, first, full, hits, ranked, matches)
            word.update(count)
            for subset, correct in robust.items():
                fixed[ts][subset] += correct
        total.update(word)
        families.update(k for k, v in word.items() if v)
    if len(roster) != 80 or total['bare_cells'] != expected or total['histories'] != 25600:
        raise ValueError('baseline or roster drift')
    ceiling = {k: sum(max(n for h, n in counts.items() if len(h) <= k) for counts in fixed.values())
               for k in range(4)}
    return dict(counts=total, affected_families=families, fixed_robust_ceiling=ceiling)


def project(binary, payload):
    proc = subprocess.run([binary], input=payload, timeout=1800, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL, env=dict(FLEXION_THREADS='1', PATH=os.environ['PATH']))
    if proc.returncode:
        raise RuntimeError(f'census bridge failed ({proc.returncode})')
    return json.loads(proc.stdout)


def measure(binary, reference):
    for language, tracks in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        for name, (_, expected, _) in tracks.items():
            print('Measuring', name, flush=True)
            table = sources[name]
            train = [table[x] for x in teach[name][:N]]
            requests = [(x, [[(i, table[x][i][0]) for i in h] for h in ALL]) for x in dev[name]]
            payload = json.dumps([CELLS, train, requests]).encode()
            responses = project(binary, payload)
            if reference and responses != project(Path('reference') / binary, payload):
                raise ValueError(f'{name}: ranked spellings or within-word list identities changed')
            yield name, summarize(table, dev[name], responses, expected)


def render(tracks, out):
    print('# Evidence histories · 80 families × 20 triples × 16 histories per track', file=out)
    print('Counts are within-task sums. Minimum clue counts use hindsight.\n', file=out)
    print('| Track | Bare correct | Need 1 | Need 2 | Need 3 | Never | Breakable | New first |', file=out)
    print('|---|---:|---:|---:|---:|---:|---:|---:|', file=out)
    for name, report in tracks.items():
        c = report['counts']
        values = [c[f'min_{k}'] for k in (0, 1, 2, 3, 'never')] + [c['broken_from_bare'], c['new_first']]
        print('| ' + name + ' | ' + ' | '.join(map(str, values)) + ' |', file=out)
    print('\n| Track | Observer | Current | + menu | + future | Order sets | Silent | Delayed |', file=out)
    print('|---|---|---:|---:|---:|---:|---:|---:|', file=out)
    for name, report in tracks.items():
        for obs in ('first', 'full'):
            keys = ('current', 'menu', 'future', 'order_sets', 'silent_singletons', 'delayed_singletons')
            values = [str(report['counts'][f'{obs}_{k}']) for k in keys]
            print(f"| {name} | {obs} | " + ' | '.join(values) + ' |', file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    reference = os.environ.get('REFERENCE')
    tracks = dict(measure(Path('target/release/examples/evidence_census'), reference))
    report = dict(sha=os.environ['GITHUB_SHA'], reference=reference, pins=PINS, tracks=tracks)
    Path('evidence.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, out)
        if reference:
            print(f'\nRanked spellings and within-word list identities matched `{reference}` on every history.', file=out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
