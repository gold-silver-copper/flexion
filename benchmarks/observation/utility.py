"""Change only the action using the same frozen probabilities and evidence."""
from collections import Counter, defaultdict
import json
import math
import os
from pathlib import Path

import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'inference'))
import reliability as lab

# Aggregate replay: B triples, B unique, N triples, N unique. Never used to rank.
REPLAY = {'Vlexique': (33123, 17521, 30002, 16603),
          'Vlexique-phon': (32040, 17201, 24597, 14432),
          'LatInfLexi': (32648, 17044, 29814, 16619),
          'PoliMorf': (32424, 16373, 20952, 11380)}


def decide(answers):
    """Candidate choices from one visible report. No gold, stratum or truth."""
    policy = {}
    accept = answers[min(answers)].validity >= .5
    for t, reply in answers.items():
        ranks = reply.rankings
        trust, ignore = ranks['trust'], ranks['ignore']
        lab.require(trust and ignore and set(trust + ignore) == set(ranks['badge']) == set(ranks['noisy']))
        policy[t] = {'badge': ranks['badge'][0], 'noisy': ranks['noisy'][0],
                     'trust': trust[0], 'ignore': ignore[0],
                     'validity': (trust if accept else ignore)[0]}
    return policy


def block(x, spelling, high, answers):
    actions = decide(answers)
    possible = list(actions.values())
    movable = any(r['trust'] != r['ignore'] for r in possible)
    p = answers[min(answers)].validity
    lab.require(all(math.isclose(r.validity, p, abs_tol=1e-9) for r in answers.values()))
    return dict(actions=actions, movable=movable, p=p, badge=.75 if high else .25,
                menu=len(lab.menu(x, spelling[0], spelling[1])))


def grade_one(info, cells, linked, valid, high, weight, counts, errors, effects):
    decisions = info['actions']
    relevance = 'different' if info['movable'] else 'same'
    link = 'linked' if linked else 'unsupported'
    size = info['menu']
    bucket = f'{link}:{relevance}:menu{size}'
    for tag in ('all', relevance, link, bucket):
        errors[tag].update(mass=weight, badge=weight*(info['badge']-valid)**2,
                           posterior=weight*(info['p']-valid)**2)
    valid_route = 'clean' if valid else 'corrupt'
    hits = {}
    for t, row in decisions.items():
        hits[t] = {a: y in cells[t] for a, y in row.items()}
        if row['trust'] == row['ignore']:
            kind = 'agreement'
        elif row['noisy'] not in (row['trust'], row['ignore']):
            kind = 'third'
        elif row['noisy'] == row['validity']:
            kind = 'follows_validity'
        else:
            kind = 'opposes_validity'
        old, new = hits[t]['badge'], hits[t]['noisy']
        effects[kind].update(mass=weight, changed=weight*(row['noisy'] != row['badge']),
                             fixes=weight*(new and not old), losses=weight*(old and not new))
    records = []
    local = Counter()
    for ts in lab.TASKS:
        if any(t not in decisions for t in ts):
            continue
        arms = {a: tuple(hits[t][a] for t in ts) for a in next(iter(decisions.values()))}
        # Diagnostic only, after ranking. This oracle sees validity, not route payoff.
        arms['oracle_validity'] = arms['trust' if valid else 'ignore']
        records.append(dict(arms=arms, valid=valid, high=high, linked=linked))
        for a, hit in arms.items():
            local[a] += int(all(hit))
    lab.require(len(records) == 10)
    counts['ceiling'] += weight * max(local['trust'], local['ignore'])
    for tag in (link, bucket):
        errors[tag].update(validity_net=weight * (local['validity'] - local['badge']),
                           noisy_net=weight * (local['noisy'] - local['badge']))
    if high:  # Count each realized truth condition once, before mixing badges.
        counts[valid_route] += local['trust'] - local['ignore']
        if linked:
            counts[valid_route + '_linked'] += local['trust'] - local['ignore']
            counts[valid_route + '_linked_reports'] += 1
    return records


def diagnostic(name, table, keys, roster, roots):
    train = [(x, table[x]) for x in keys]
    caller = lab.Caller(train, lab.train_pool(lab.experiment.BINARY, table, keys, roots))
    responses = lab.collect(table, train, roster, caller)
    blocks, counts, errors, effects = [], Counter(), defaultdict(Counter), defaultdict(Counter)
    for x in roster:
        family = []
        for s in lab.SLOTS:
            possible = lab.support(caller.constructors['joins'], x, s)
            true, false = lab.reports(x, possible, table[x][s])
            for valid, high in lab.paired.CONDITIONS:
                linked, answers = responses[x, s, valid, high]
                z = true if valid else false
                lab.require(linked == (z in possible))
                info = block(x, (possible, z), high, answers)
                weight = 3 if valid == high else 1
                family.extend(grade_one(info, table[x], linked, valid, high, weight, counts, errors, effects))
        blocks.append(family)
    summary = lab.paired.grade(blocks)['slices']
    weighted = summary['weighted']
    arms = weighted['arms']
    lab.require(tuple(arms[m][k] for m in ('badge', 'noisy') for k in ('triples', 'unique')) == REPLAY[name])
    # Reuse the frozen paired estimator for both new contrasts, checking
    # whole-family deltas without pretending cells are independent.
    def interval(after, before):
        gains = []
        for family in blocks:
            gains.append(sum((3 if r['valid'] == r['high'] else 1) *
                             (all(r['arms'][after]) - all(r['arms'][before])) for r in family))
        net = sum(gains)
        lab.require(net == arms[after]['triples'] - arms[before]['triples'])
        lo, hi, n = lab.paired._interval(gains, [480]*len(gains))
        lab.require(n == 2000)
        strongest = max(gains) if net >= 0 else min(gains)
        return dict(net=net, points=100*net/38400, ci=[lo, hi], net_without_strongest=net-strongest)
    counts['headroom'] = counts['ceiling'] - arms['badge']['triples']
    lab.require(counts['ceiling'] >= max(arms[a]['triples'] for a in ('trust', 'ignore', 'badge', 'validity')))
    g, h = counts['clean'], -counts['corrupt']
    lab.require(sum(e['losses'] for e in effects.values()) == weighted['paired']['arms']['noisy']['unique']['loss'])
    lab.require(errors['all']['mass'] == 3840 and sum(e['mass'] for e in effects.values()) == 19200)
    return dict(weighted=weighted, linked_false=summary['linked_false'], effects=effects,
                linked_gain=counts['clean_linked'], linked_harm=-counts['corrupt_linked'],
                linked_valid_n=counts['clean_linked_reports'], linked_false_n=counts['corrupt_linked_reports'],
                validity_vs_badge=interval('validity', 'badge'), noisy_vs_validity=interval('noisy', 'validity'),
                clean_gain=g, invalid_cost=h, crossing=h/(g+h) if g > 0 and h > 0 else None,
                report_ceiling=counts['ceiling'], headroom=counts['headroom'], brier_sums=errors)


def run():
    result = {}
    for lang, names in lab.TRACKS.items():
        tables, _, links = lab.load(lang)
        teach, dev, _ = lab.split(tables, links)
        groups = lab.families(tables, links)
        for name in names:
            print('Diagnostic:', name, flush=True)
            result[name] = diagnostic(name, tables[name], teach[name][:lab.N], dev[name], groups[name])
    return result


def render(tracks, out):
    print('## Fixed-policy attribution · weighted triples /38,400 units, 80 families per track\n', file=out)
    print('|Track|Ignore|Badge|Validity|Noisy|Route ceiling|Validity − badge pp [95%]|G|H|Crossover|', file=out)
    print('|---|---:|---:|---:|---:|---:|---|---:|---:|---:|', file=out)
    for name, row in tracks.items():
        a = row['weighted']['arms']
        d = row['validity_vs_badge']
        lo, hi = d['ci']
        p = row['crossing']
        values = [name, *(a[k]['triples'] for k in ('ignore', 'badge', 'validity', 'noisy')),
                  row['report_ceiling'], f"{d['points']:+.2f} [{lo:+.2f}, {hi:+.2f}]",
                  row['clean_gain'], row['invalid_cost'], round(p, 4) if p is not None else '—']
        print('| ' + ' | '.join(map(str, values)) + ' |', file=out)
    print('\nThe ceiling and oracle use labels only after ranking. Crossover is descriptive, not a fitted threshold.', file=out)
    print('\n|Track|Oracle validity|V fixes/breaks|N fixes/breaks|N agreement overrides: fixes/breaks|Linked V fixes/breaks (false only)|Linked Brier badge / posterior|Linked G / H (raw)|', file=out)
    print('|---|---:|---:|---:|---:|---:|---:|---:|', file=out)
    for name, row in tracks.items():
        def moves(mode, arm):
            entry = row[mode]['paired']['arms'][arm]['triple']
            return f"{entry['fix']}/{entry['loss']}"
        e = row['effects']['agreement']
        b = row['brier_sums']['linked']
        scores = f"{b['badge']/b['mass']:.4f}/{b['posterior']/b['mass']:.4f}" if b['mass'] else '—'
        print(f"|{name}|{row['weighted']['arms']['oracle_validity']['triples']}|{moves('weighted', 'validity')}|"
              f"{moves('weighted', 'noisy')}|{e['fixes']}/{e['losses']}|{moves('linked_false', 'validity')}|"
              f"{scores}|{row['linked_gain']}/{row['linked_harm']}|", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    try:
        tracks = run()
    except Exception as error:
        tb = error.__traceback__
        while tb.tb_next:
            tb = tb.tb_next
        print('Stopped:', type(error).__name__, Path(tb.tb_frame.f_code.co_filename).name, tb.tb_lineno)
        raise
    Path('utility.json').write_text(json.dumps(dict(sha=os.environ['GITHUB_SHA'], tracks=tracks), indent=2))
    with Path('utility.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('utility.md').read_text(), file=out)
