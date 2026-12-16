"""Reliability of supported reports: no confirmation data and no raw output."""
from collections import Counter, defaultdict
from dataclasses import dataclass
import json
import math
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT / name) for name in ('pilot', 'lab', 'compatibility')]
import analogy
import codec
import experiment
import joins
import noisy
import paired
import templates
from clues import SLOTS, TRACKS
from edge_profiles import routes_for, train_pool
from one_question import OPTIONS, TASKS
from pilot import N, families, order, split
from route_deletion import REPLAY
from routes import Rules
from sources import PINS, load


def require(condition):
    if not condition:
        raise ValueError('decision invariant failed')


def support(model, x, s):
    """Public menu of *possible observations*, before consulting any labels."""
    key = model._check(x, s, None)
    pools = [set(model._generate((t, 'E', s), key)) for t in SLOTS if t != s]
    require(all(p == pools[0] for p in pools))
    scores = {joins.nfc(y): model.score(x, s, None, joins.nfc(y)) for y in pools[0]}
    return sorted(sorted(scores), key=scores.get, reverse=True)


def reports(x, eligible, accepted):
    # The intervention author may see this source cell, never target labels.
    require(all(y == joins.nfc(y) for y in accepted))
    wrong = next((y for y in eligible if y not in accepted), None)
    if wrong is None:
        wrong = x + 'z'
        while wrong in accepted or wrong in eligible:
            wrong += 'z'
    return accepted[0], wrong


def menu(x, possible, z):
    offered = {x, z, *possible[:8]}
    if len(offered) < 2:
        offered.add(x + 'z')
    return sorted(offered)


@dataclass
class Choice:
    rankings: dict
    confidence: dict
    validity: float


class Caller:
    def __init__(self, train, pool):
        self.rules = Rules(train)
        self.pool = pool
        self.constructors = dict(joins=joins.Model(train), templates=templates.Model(train),
                                 codec=codec.Model(train))
        self.prob = noisy.Model(train)
        self.analogy = analogy.Model(train)

    def choose(self, x, s, z, possible, ranks, high):
        """No truth flag, other condition, family index or held-out table here."""
        prior = 0.75 if high else 0.25
        offered = menu(x, possible, z)
        choices = {}
        for t in SLOTS:
            if s == t:
                continue
            clue = (s, z)
            dist, validity, rest = self.prob.infer(x, s, t, [(z, prior, 'origin')], offered)
            require(math.isclose(sum(dist.values()) + rest, 1.0, abs_tol=1e-9))
            require(all(y and math.isfinite(p) and p >= 0 for y, p in dist.items()))
            supplied = routes_for(self.rules, ranks, x, t, clue)
            plain = routes_for(self.rules, ranks, x, t, None)
            trust = self.pool.rank(t, s, supplied)
            ignore = self.pool.rank(t, 0, plain)
            both = list(dict.fromkeys(trust + ignore))
            badge = both if high else list(dict.fromkeys(ignore + trust))
            by_mass = lambda y: dist.get(y, 0.0)
            posterior = sorted(badge, key=by_mass, reverse=True)
            analog = sorted(badge, key=lambda y: self.analogy.score(x, t, clue, y), reverse=True)
            require(badge and sorted(badge) == sorted(posterior) == sorted(analog))
            outcomes = dict(trust=trust, ignore=ignore, both=both, badge=badge,
                            noisy=posterior, analogy=analog, grammar=supplied['given'],
                            bare=plain['bare'], open_noisy=sorted((y for y in dist if dist[y] > 0),
                                                                 key=by_mass, reverse=True)[:3])
            for name, model in self.constructors.items():
                outcomes[name] = model.propose(x, t, clue)
                outcomes['bare_' + name] = model.propose(x, t)
            confidence = dict(noisy=by_mass(posterior[0]), badge=max(prior, 1-prior))
            choices[t] = Choice(outcomes, confidence, validity['origin'])
        p = [choice.validity for choice in choices.values()]
        require(len(p) == 5 and max(p) - min(p) < 1e-9)
        return choices


def collect(table, train, roster, caller):
    possible = {(x, s): support(caller.constructors['joins'], x, s) for x in roster for s in SLOTS}
    observed = {(x, s): reports(x, possible[x, s], table[x][s]) for x in roster for s in SLOTS}
    choices = {}
    bare = {}
    for s in SLOTS:
        for valid in (True, False):
            observations = [(x, observed[x, s][int(not valid)]) for x in roster]
            for x, clue, ranks in experiment.grammar(train, s, observations):
                z = clue[s]
                for high in (True, False):
                    current = caller.choose(x, s, z, possible[x, s], ranks, high)
                    for t, choice in current.items():
                        for arm, items in choice.rankings.items():
                            if arm in ('ignore', 'bare') or arm.startswith('bare_'):
                                require(bare.setdefault((x, t, arm), items) == items)
                    choices[x, s, valid, high] = z in possible[x, s], current
    require(len(choices) == len(roster)*24)
    return choices


def correct(items, accepted):
    return bool(items) and items[0] in accepted


def selective(rows):
    # Fixed condition-wise coverage comparison. The hash is independent of outcomes.
    n = len(rows)
    require(n == 4800)
    result = {}
    for arm in ('badge', 'noisy'):
        ranked = sorted(rows, key=lambda r: (-r[0][arm], r[1]))
        at_budget = ranked[:3*n//4]
        natural = [r for r in ranked if r[0][arm] >= 2/3]
        def costs(selected):
            errors = sum(not all(r[2][arm]) for r in selected)
            return dict(answered=len(selected), wrong=errors, abstain=n-len(selected),
                        risk=errors/len(selected) if selected else None,
                        loss=(errors+(n-len(selected))/3)/n)
        result[arm] = dict(matched=costs(at_budget), threshold=costs(natural))
    return result


def score(roster, table, choices):
    blocks = [[] for _ in roster]
    reports_by_type = Counter(dict.fromkeys(('true_linked', 'true_unlinked', 'false_linked', 'false_unlinked'), 0))
    brier = Counter()
    linked_families = set()
    conditions = {}
    for valid, high in paired.CONDITIONS:
        tag = ('true' if valid else 'false') + ('_high' if high else '_low')
        hits, asks = defaultdict(Counter), Counter()
        ranked = []
        for i, x in enumerate(roster):
            for s in SLOTS:
                linked, by_target = choices[x, s, valid, high]
                if not valid and linked:
                    linked_families.add(i)
                if high:
                    reports_by_type[('true' if valid else 'false') + ('_linked' if linked else '_unlinked')] += 1
                posterior = next(iter(by_target.values())).validity
                for label, prob in [('badge', .75 if high else .25), ('noisy', posterior)]:
                    for regime, weight in [('weighted', 3 if valid == high else 1),
                                           ('reversed', 1 if valid == high else 3)]:
                        brier[regime + '_' + label] += weight * (prob-int(valid))**2
                cells = {}
                for t, answer in by_target.items():
                    gold = set(table[x][t])
                    cells[t] = {arm: correct(items, gold) for arm, items in answer.rankings.items()}
                    for arm, items in answer.rankings.items():
                        hits[arm].update(unique=int(cells[t][arm]), reachable=int(not gold.isdisjoint(items)),
                                         candidates=len(items), gaps=int(not items), multiple=int(len(items) > 1),
                                         harm_vs_ignore=int(cells[t]['ignore'] and not cells[t][arm]))
                for ts in TASKS:
                    if s in ts:
                        continue
                    joint = {a: tuple(cells[t][a] for t in ts) for a in hits}
                    for a, outcome in joint.items():
                        reachable = all(not set(table[x][t]).isdisjoint(by_target[t].rankings[a]) for t in ts)
                        hits[a].update(triples=int(all(outcome)), joint_reach=int(reachable),
                                       whole_harm_vs_ignore=int(all(joint['ignore']) and not all(outcome)))
                    blocks[i].append(dict(valid=valid, high=high, linked=linked, arms=joint))
                    conf = {a: min(by_target[t].confidence[a] for t in ts) for a in ('badge', 'noisy')}
                    ranked.append((conf, order('coverage', (x, s, ts)), joint))
                    other = min(j for j in OPTIONS[ts] if j != s)
                    reply = choices[x, other, True, high][1]
                    success = all(correct(reply[t].rankings['trust'], set(table[x][t])) for t in ts)
                    asks.update(attempts=1, replied_correct=int(success), silent_correct=int(all(joint['badge'])))
        for row in hits.values():
            row.update(headroom=row['reachable']-row['unique'], joint_headroom=row['joint_reach']-row['triples'])
        require(asks['attempts'] == 4800)
        for case in ('replied', 'silent'):
            asks[case + '_loss'] = .1 + (4800 - asks[case + '_correct']) / 4800
        conditions[tag] = dict(arms=hits, ask=asks, selective=selective(ranked))
    result = paired.grade(blocks)
    require(sum(reports_by_type.values()) == 960)
    result['reports'] = reports_by_type
    result['linked_false_families'] = len(linked_families)
    result['brier'] = {k: v / (480 * 8) for k, v in brier.items()}
    result['conditions'] = conditions
    weighted = result['slices']['weighted']
    for arm, counts in weighted['arms'].items():
        for metric in ('unique', 'triples'):
            expected = sum((3 if k in ('true_high', 'false_low') else 1) * r['arms'][arm][metric]
                           for k, r in conditions.items())
            require(counts[metric] == expected)
    return result


def evaluate(name, table, keys, roster, groups):
    require(len(set(keys)) == N and len({groups[x] for x in roster}) == 80)
    require(not {groups[x] for x in keys}.intersection(groups[x] for x in roster))
    caller = Caller([(x, table[x]) for x in keys], train_pool(experiment.BINARY, table, keys, groups))
    answers = collect(table, [(x, table[x]) for x in keys], roster, caller)
    result = score(roster, table, answers)
    for tag in ('true_high', 'true_low'):
        rows = result['conditions'][tag]['arms']
        require((rows['trust']['unique'], rows['trust']['triples'], rows['grammar']['triples']) == REPLAY[name])
    result['work'] = dict(noisy=caller.prob.stats(), joins=caller.constructors['joins'].stats(),
                          templates=caller.constructors['templates'].stats(), analogy=caller.analogy.stats(),
                          codec_classes=len(caller.constructors['codec']._s.classes),
                          codec_rules=sum(map(len, caller.constructors['codec']._s.rules)),
                          channels=sum(len(v) for v in caller.prob.by_strip.values()),
                          transfer_edges=sum(len(row) for index in caller.prob.trans.values() for row in index.values()),
                          selector=caller.pool.bin_counts())
    return result


def decide(tracks):
    passed, safe = set(), True
    for lang, names in TRACKS.items():
        for name in names:
            row = tracks[name]
            slices = row['slices']
            diff = slices['weighted']['noisy_vs_badge']
            linked = slices['linked_false']['noisy_vs_badge']
            if (diff['point'] >= 1 and diff['lower'] > 0 and diff['net_without_best'] > 0
                    and row['linked_false_families'] >= 2 and linked['point'] is not None and linked['point'] > 0
                    and linked['net_without_best'] is not None and linked['net_without_best'] > 0):
                passed.add(lang)
            safe &= (diff['point'] >= 0 and slices['weighted']['paired']['arms']['noisy']['unique']['net'] >= 0
                     and slices['clean']['paired']['arms']['noisy']['unique']['loss'] == 0
                     and row['brier']['weighted_noisy'] < row['brier']['weighted_badge'])
    return dict(qualified=sorted(passed), safe=safe, advance=len(passed) >= 2 and safe)


def run():
    tracks = {}
    for language, names in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name in names:
            print('Discovery:', name, flush=True)
            tracks[name] = evaluate(name, sources[name], teach[name][:N], dev[name], groups[name])
    return dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks, decision=decide(tracks))


def render(result, out):
    print('## Reliability · old discovery families only\n', result['decision'], file=out)
    print('\n| Track | Linked false /480 | Noisy Brier | Badge Brier | Noisy vs badge pp [95%] | Linked false pp | Clean cell breaks |', file=out)
    print('|---|---:|---:|---:|---|---:|---:|', file=out)
    for name, row in result['tracks'].items():
        slices = row['slices']
        diff = slices['weighted']['noisy_vs_badge']
        linked = slices['linked_false']['noisy_vs_badge']['point']
        loss = slices['clean']['paired']['arms']['noisy']['unique']['loss']
        print(f"|{name}|{row['reports'].get('false_linked', 0)}|{row['brier']['weighted_noisy']:.4f}|"
              f"{row['brier']['weighted_badge']:.4f}|{diff['point']:+.2f} [{diff['lower']:+.2f}, {diff['upper']:+.2f}]|"
              f"{round(linked, 2) if linked is not None else '—'}|{loss}|", file=out)
    print('\nWeighted effects pair 80 families per track. Clean breaks vs badge out of 4,800 decisions (two badges).', file=out)
    print('\n|Track|True linked|True unlinked|False linked|False unlinked|Families with linked error|', file=out)
    print('|---|---:|---:|---:|---:|---:|', file=out)
    for name, row in result['tracks'].items():
        parts = [row['reports'][key] for key in ('true_linked', 'true_unlinked', 'false_linked', 'false_unlinked')]
        print('| ' + ' | '.join(map(str, [name, *parts, row['linked_false_families']])) + ' |', file=out)
    print('\n| Track | Arm | Weighted unique % | Weighted triples % | Triple fixes / breaks vs badge (weighted) |', file=out)
    print('|---|---|---:|---:|---|', file=out)
    for name, row in result['tracks'].items():
        weighted = row['slices']['weighted']
        for arm, r in weighted['arms'].items():
            pair = weighted['paired']['arms'].get(arm, {}).get('triple')
            change = f"{pair['fix']}/{pair['loss']}" if pair else '—'
            print(f"|{name}|{arm}|{100*r['unique_rate']:.2f}|{100*r['triple_rate']:.2f}|{change}|", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    try:
        result = run()
        Path('reliability.json').write_text(json.dumps(result, indent=2, allow_nan=False))
        with Path('report.md').open('w') as out:
            render(result, out)
        with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
            print(Path('report.md').read_text(), file=out)
    except Exception as error:
        trace = error.__traceback__
        while trace.tb_next:
            trace = trace.tb_next
        print('Stopped:', type(error).__name__, Path(trace.tb_frame.f_code.co_filename).name, trace.tb_lineno)
        raise
