"""Delete only the independent vote; hold the generated spellings fixed."""
from collections import Counter, defaultdict
import json
import os
from pathlib import Path

import construct
from clues import TRACKS, SLOTS
from joins import Model, nfc, nfd
from one_question import TASKS, OPTIONS
from pilot import N, split
from sources import load, PINS

MODES = ('original', 'delete', 'any_link', 'same_witness')
REPLAY = {'Vlexique': (2195, 2291), 'Vlexique-phon': (2175, 2285),
          'LatInfLexi': (2150, 2312), 'PoliMorf': (1200, 2294)}


def masks(c, e, t, mode):
    third = {'original': t, 'delete': 0, 'any_link': t if e else 0, 'same_witness': e & t}
    return c & e & t, c & e, third[mode], c


def contrast(model, x, target, clue):
    # Retain the frozen search. Rebuild the ranking separately from its masked postings.
    original = model.propose(x, target, clue)
    key = nfd(x)
    citations, evidence, transfers = model._tiers(key, target, clue)
    pool = sorted(citations.keys() | transfers.keys())
    if len(set(map(nfc, pool))) != len(pool):
        raise ValueError('duplicate canonical output')
    context = [model.context.get((target, k, key[-k:]), 0) for k in (3, 2, 1)]
    scores = {mode: {} for mode in MODES}
    for raw in pool:
        y = nfc(raw)
        c, t = citations.get(raw, 0), transfers.get(raw, 0)
        for mode in MODES:
            score = []
            for mask in masks(c, evidence, t, mode):
                score.extend((mask & k).bit_count() for k in context)
                score.append(mask.bit_count())
            score.append(-sum(char not in model.segments for char in y))
            scores[mode][y] = tuple(score)
        if scores['original'][y] != model.score(x, target, clue, y):
            raise ValueError('original score drift')
    orders = {mode: sorted(sorted(row), key=row.get, reverse=True) for mode, row in scores.items()}
    if original != orders['original'][:3] or any(set(row) != set(scores['original']) for row in orders.values()):
        raise ValueError('ranking or inventory drift')
    bare = model.propose(x, target)
    if not evidence and citations and any(orders[m][:1] != bare[:1] for m in MODES[1:]):
        raise ValueError('unlinked transfer outranked citation')
    tied = {m: len(v) > 1 and scores[m][v[0]] == scores[m][v[1]] for m, v in orders.items()}
    return bare, orders, bool(evidence), bool(citations), bool(transfers), tied


def evaluate(model, table, train, roster, misleading):
    rows = defaultdict(Counter)
    cells, triples = defaultdict(list), defaultdict(list)
    properties = Counter()
    slices = {link: {mode: Counter() for mode in MODES} for link in ('linked', 'unlinked')}
    for i, x in enumerate(roster):
        hits = {}
        for s in SLOTS:
            donor = train[i][1] if misleading else table[x]
            z = donor[s][0]
            if misleading and z in table[x][s]:
                raise ValueError('donor collision')
            for t in SLOTS:
                if s == t:
                    continue
                bare, orders, e, c, transfer, tied = contrast(model, x, t, (s, z))
                gold = set(table[x][t])
                properties.update(no_E=int(not e), no_C=int(not c), no_T=int(not transfer),
                                  inventory=len(orders['original']),
                                  reachable=int(not gold.isdisjoint(orders['original'])))
                right = lambda order: bool(order) and order[0] in gold
                broken = right(bare) and not right(orders['original'])
                properties.update(bare=int(right(bare)), broken=int(broken), unlinked_broken=int(broken and not e))
                for mode, order in orders.items():
                    hit = right(order)
                    hits[s, t, mode] = hit
                    detail = slices['linked' if e else 'unlinked'][mode]
                    detail.update(total=1, broken=int(broken), restored=int(broken and hit),
                                  changed=int(order[:1] != orders['original'][:1]),
                                  lost=int(right(orders['original']) and not hit),
                                  tied=int(tied[mode]), restored_tied=int(broken and hit and tied[mode]),
                                  broken_no_C=int(broken and not c), broken_no_T=int(broken and not transfer),
                                  unresolved_no_C=int(broken and not hit and not c),
                                  unresolved_no_T=int(broken and not hit and not transfer))
                    cells[mode].append(hit)
                    rows[mode].update(correct=int(hit), restored=int(broken and hit),
                                      changed=int(order[:1] != orders['original'][:1]),
                                      reached3=int(not gold.isdisjoint(order[:3])))
        for targets in TASKS:
            for s in OPTIONS[targets]:
                for mode in MODES:
                    triples[mode].append(all(hits[s, t, mode] for t in targets))
    for mode in MODES:
        rows[mode] = dict(rows[mode], triples=sum(triples[mode]),
                          cells_vs_original=construct.paired(cells['original'], cells[mode], 30),
                          triples_vs_original=construct.paired(triples['original'], triples[mode], 60))
    return dict(properties=properties, modes=rows, slices=slices)


def run():
    result = {}
    for language, names in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        for name in names:
            table = sources[name]
            train = [(x, table[x]) for x in teach[name][:N]]
            model = Model(train)
            pair = {k: evaluate(model, table, train, dev[name], k == 'donor') for k in ('actual', 'donor')}
            for k, row in pair.items():
                expected = REPLAY[name][1] if k == 'actual' else 0
                if row['properties']['bare'] != REPLAY[name][0] or row['modes']['original']['correct'] != expected:
                    raise ValueError('frozen totals did not replay')
            pair['observed_clean'] = {m: not pair['actual']['modes'][m]['cells_vs_original']['loss']
                                      and not pair['actual']['modes'][m]['triples_vs_original']['loss']
                                      for m in MODES[1:]}
            pair['work'] = model.stats()
            result[name] = pair
    return result


def render(tracks, out):
    print('## Third-tier diagnostic · correct /2,400 on old development questions\n', file=out)
    print('|Track|Clue|No E|Bare|Original|Delete|Any link|Same witness|Restored by deletion / bare hits broken by original|', file=out)
    print('|---|---|---:|---:|---:|---:|---:|---:|---:|', file=out)
    for name, pair in tracks.items():
        for tag in ('actual', 'donor'):
            row = pair[tag]
            p, m = row['properties'], row['modes']
            values = [name, tag, p['no_E'], p['bare'], *(m[k]['correct'] for k in MODES),
                      f"{m['delete']['restored']} / {p['broken']}"]
            print('| ' + ' | '.join(map(str, values)) + ' |', file=out)


    print('\n|Track|Mode|Donor linked recoveries/breaks|Donor unlinked recoveries/breaks|Actual fixes/losses|', file=out)
    print('|---|---|---:|---:|---:|', file=out)
    for name, pair in tracks.items():
        for m in MODES[1:]:
            values = [name, m]
            for link in ('linked', 'unlinked'):
                r = pair['donor']['slices'][link][m]
                values.append(f"{r['restored']}/{r['broken']}")
            p = pair['actual']['modes'][m]['cells_vs_original']
            values.append(f"{p['fix']}/{p['loss']}")
            print('| ' + ' | '.join(values) + ' |', file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    try:
        tracks = run()
    except Exception as error:
        trace = error.__traceback__
        while trace.tb_next:
            trace = trace.tb_next
        print(type(error).__name__, Path(trace.tb_frame.f_code.co_filename).name, trace.tb_lineno)
        raise
    Path('transfer.json').write_text(json.dumps(dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks), indent=2))
    with Path('transfer.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('transfer.md').read_text(), file=out)
