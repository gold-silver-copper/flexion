"""Retrain route deletions; distinguish outcome, winner, and ranked-list changes."""
import json
import os
import random
from collections import Counter, defaultdict
from pathlib import Path

from active import folds
from clues import SLOTS, TRACKS
from edge_profiles import projections, routes_for
from one_question import OPTIONS, TASKS
from pilot import N, SEED, families, split
from routes import Pool, Rules
from sources import PINS, load

# Aggregate replay from the source-isolated control, not fitting targets.
REPLAY = {'Vlexique': (2351, 4649, 4482), 'Vlexique-phon': (2317, 4553, 4347),
          'LatInfLexi': (2332, 4576, 4504), 'PoliMorf': (2400, 4800, 4566)}
GRAMMAR = {'none': (), 'bare': ('bare',), 'given': ('given',), 'both': ('given', 'bare')}
RULES = {'none': (), 'citation': ('citation',), 'source': ('source',), 'both': ('citation', 'source')}
FULL = 'both/both'
ARMS = {f'{g}/{r}': grammar + rules + ('copy',)
        for g, grammar in GRAMMAR.items() for r, rules in RULES.items()}
ARMS['no-copy'] = ARMS[FULL][:-1]
ARMS['first-only'] = ARMS[FULL]
# Each judge receives full evidence, but may only admit the indicated inventory.
JUDGES = {'judge-given': 'bare/both', 'judge-both': 'none/both'}


def restrict(arm, routes):
    if arm in JUDGES:
        return routes
    return {k: (routes[k][:1] if arm == 'first-only' else routes[k]) if k in ARMS[arm] else []
            for k in ARMS[FULL]}


def winners(routes):
    # Counter preserves insertion order for equal votes.
    counts = Counter(items[0] for route in ARMS[FULL] if (items := routes[route]))
    return [form for form, _ in counts.most_common()]


def inputs(binary, table, fit, held):
    train = [(x, table[x]) for x in fit]
    rules = Rules(train)
    for x, cells, ranks in projections(binary, train, [(x, table[x]) for x in held]):
        for s in range(7):
            clue = (s, cells[s][0]) if s else None
            for t in SLOTS:
                if t != s:
                    yield x, s, t, routes_for(rules, ranks, x, t, clue)


def train_pools(binary, table, keys, roots):
    pools = {arm: Pool() for arm in ARMS}
    pools.update({judge: Pool(ARMS[absent]) for judge, absent in JUDGES.items()})
    for fit, held in folds(keys, roots):
        if {roots[x] for x in fit} & {roots[x] for x in held}:
            raise ValueError('overlapping teaching families')
        # Preserve bare teaching questions: the marginal prior pools sources.
        for x, s, t, routes in inputs(binary, table, fit, held):
            for arm, pool in pools.items():
                pool.observe(t, s, restrict(arm, routes), table[x][t])
    return pools


def check_restriction(full, judge, absent):
    inventory = set(absent)
    if set(judge) != inventory or judge != [x for x in full if x in inventory]:
        raise ValueError('judging changed the inventory or the restricted order')


def grade(before, after, accepted):
    old = bool(before) and before[0] in accepted
    new = bool(after) and after[0] in accepted
    covered = not accepted.isdisjoint(after)
    return dict(correct=int(new), covered=int(covered), candidates=len(after),
                winner_changed=int(before[:1] != after[:1]), list_changed=int(before != after),
                fixes=int(new and not old), losses=int(old and not new),
                lost_coverage=int(old and not covered), lost_rank=int(old and covered and not new),
                old_winner_retained_on_loss=int(old and not new and before[0] in after))


def summarize(by_word):
    result = Counter()
    for row in by_word:
        result.update(row)
    changes = [row['triple_fixes'] - row['triple_losses'] for row in by_word]
    rng = random.Random(SEED)
    draws = sorted(sum(rng.choices(changes, k=len(changes))) for _ in range(2000))
    scale = 100 / result['trials']
    if result['lost_rank'] + result['lost_coverage'] != result['losses']:
        raise ValueError('missing regression mechanism')
    return dict(result, changed_families=sum(bool(r['winner_changed']) for r in by_word),
                list_changed_families=sum(bool(r['list_changed']) for r in by_word),
                triple_points=sum(changes)*scale, ci=[draws[49]*scale, draws[1949]*scale],
                net_without_best=sum(changes)-max(0, max(changes)))


def evaluate(binary, table, keys, roster, roots, expected):
    held = {roots[x] for x in roster}
    if len(roster) != 80 or len(held) != 80 or len(keys) != N or {roots[x] for x in keys} & held:
        raise ValueError('unexpected or overlapping roster')
    pools = train_pools(binary, table, keys, roots)
    predictions = defaultdict(dict)
    for x, s, t, routes in inputs(binary, table, keys, roster):
        if not s:
            continue
        outputs = {k: p.rank(t, s, restrict(k, routes)) for k, p in pools.items()}
        outputs.update(plurality=winners(routes), grammar=routes['given'])
        for judge, absent in JUDGES.items():
            check_restriction(outputs[FULL], outputs[judge], outputs[absent])
        predictions[x][s, t] = outputs
    contrasts = {arm: (FULL, arm) for arm in (*pools, 'plurality', 'grammar')}
    for judge, absent in JUDGES.items():
        contrasts[f'{judge} → {absent}'] = (judge, absent)
    counts = defaultdict(list)
    for x in roster:
        if len(predictions[x]) != 30:
            raise ValueError('incomplete responses')
        hits = defaultdict(dict)
        word = defaultdict(Counter)
        for (s, t), answers in predictions[x].items():
            accepted = set(table[x][t])
            for label, (before, after) in contrasts.items():
                row = grade(answers[before], answers[after], accepted)
                word[label].update(row)
                hits[after][s, t] = row['correct']
        for ts in TASKS:
            for s in OPTIONS[ts]:
                complete = {arm: all(answers[s, t] for t in ts) for arm, answers in hits.items()}
                for label, (before, after) in contrasts.items():
                    a, b = complete[before], complete[after]
                    word[label].update(trials=1, triples=int(b), triple_fixes=int(b and not a),
                                       triple_losses=int(a and not b))
        for arm, row in word.items():
            counts[arm].append(row)
    report = {arm: summarize(words) for arm, words in counts.items()}
    if (report[FULL]['correct'], report[FULL]['triples'], report['grammar']['triples']) != expected:
        raise ValueError('frozen control replay failed')
    for judge, absent in JUDGES.items():
        second = report[f'{judge} → {absent}']
        for prefix in ('', 'triple_'):
            def net(row):
                return row[prefix + 'fixes'] - row[prefix + 'losses']
            if net(report[judge]) + net(second) != net(report[absent]):
                raise ValueError('route contrast did not telescope')
    for arm, pool in pools.items():
        report[arm].update(pool.bin_counts())
    return report


def render(tracks, out):
    print('# Retrained deletions · changes relative to both/both unless an arrow names the contrast', file=out)
    print('Judge rows preserve votes, not proposal rights. Both inventory and restricted order checks passed.', file=out)
    print('Grammar / suffix routes, plus copy unless marked. 2,400 questions and 4,800 triples per track.', file=out)
    for name, arms in tracks.items():
        print(f'\n## {name}\n', file=out)
        print('| Arm | Correct | Triples | Winner Δ count | List Δ count | Affected families | Lost coverage | Lost rank |', file=out)
        print('|---|---:|---:|---:|---:|---:|---:|---:|', file=out)
        for arm, row in arms.items():
            print(f"| {arm} | {row['correct']} | {row['triples']} | {row['winner_changed']} | "
                  f"{row['list_changed']} | {row['changed_families']} | {row['lost_coverage']} | {row['lost_rank']} |", file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    binary = Path('target/release/examples/evidence_census')
    tracks = {}
    for language, names in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name in names:
            print('Measuring', name, flush=True)
            tracks[name] = evaluate(binary, sources[name], teach[name][:N], dev[name], groups[name], REPLAY[name])
    report = dict(sha=os.environ['GITHUB_SHA'], pins=PINS, routes=ARMS,
                  judge_inventories=JUDGES, tracks=tracks)
    Path('deletion.json').write_text(json.dumps(report, indent=2))
    with Path('report.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
