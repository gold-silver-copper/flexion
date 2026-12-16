"""One-source-at-a-time inference. Only the caller of predict has evaluation labels."""
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / 'pilot'))
from active import folds
from clues import SLOTS
from edge_profiles import projections, routes_for
from pilot import N
from pool_reference import Reference
from routes import Pool, Rules
from sources import CELLS

BINARY = Path('target/release/examples/evidence_census')
LOCAL = ('relation', 'latent', 'analogy', 'transducer')
SIMPLE = ('citation', 'source', 'copy')


def process(command, payload):
    p = subprocess.run(command, input=json.dumps(payload).encode(), stdout=subprocess.PIPE,
                       stderr=subprocess.DEVNULL, timeout=900,
                       env=dict(PATH=os.environ['PATH'], FLEXION_THREADS='1', PYTHONHASHSEED='0'))
    if p.returncode:
        raise RuntimeError(f'private inference failed ({p.returncode})')
    return json.loads(p.stdout)


def fit(table, keys, groups):
    pools = dict(full=Pool(), judge=Pool(SIMPLE), supplied_judge=Pool(('bare', *SIMPLE)), simple=Pool())
    refs = dict(full=Reference(), simple=Reference())
    seen = set()
    for fit_keys, held in folds(keys, groups):
        if seen.intersection(held) or {groups[x] for x in fit_keys} & {groups[x] for x in held}:
            raise ValueError('overlap in teaching folds')
        seen.update(held)
        train = [(x, table[x]) for x in fit_keys]
        rules = Rules(train)
        rows = list(projections(BINARY, train, [(x, table[x]) for x in held]))
        refs['full'].teach(train, rows)
        refs['simple'].teach(train, [(x, cells, {}) for x, cells, _ in rows])
        for x, cells, ranked in rows:
            for s in range(7):
                clue = (s, cells[s][0]) if s else None
                for t in SLOTS:
                    if s != t:
                        votes = routes_for(rules, ranked, x, t, clue)
                        for name, pool in pools.items():
                            use = dict(votes, bare=[], given=[]) if name == 'simple' else votes
                            pool.observe(t, s, use, cells[t])
    if seen != set(keys):
        raise ValueError('missing teaching fold')
    return pools, refs


def grammar(train, source, observations):
    words = [(x, [[], [(source, z)]]) for x, z in observations]
    rows = process([BINARY, '--source', str(source)], [CELLS, [cells for _, cells in train], words])
    for (x, z), pair in zip(observations, rows, strict=True):
        ranks = {}
        for s, row in zip((0, source), pair, strict=True):
            for t, (j, forms) in zip((i for i in SLOTS if i != s), row, strict=True):
                if t != j:
                    raise ValueError('target identity drift')
                ranks[s, t] = forms
        yield x, {source: z}, ranks


def attach(answers, name, lists):
    for (key, row), (x, s, t, ranked) in zip(answers.items(), lists, strict=True):
        if (x, s, t) != key or sorted(row['simple']) != sorted(ranked):
            raise ValueError('changed request identity or candidate inventory')
        row[name] = ranked


def predict(train, fitted, source, observations, meter=False):
    pools, refs = fitted
    rules = Rules(train)
    requests, answers = [], {}
    # Construct the proposals and finish local scoring before asking either grammar.
    for x, z in observations:
        targets = []
        for t in SLOTS:
            if t == source:
                continue
            votes = routes_for(rules, {(0, t): [], (source, t): []}, x, t, (source, z))
            inventory = pools['simple'].rank(t, source, votes)
            targets.append((t, inventory))
            answers[x, source, t] = dict(simple=inventory, citation=votes['citation'])
        requests.append((x, z, targets))
    local, costs = process([sys.executable, '-B', HERE / 'local_rank.py'],
                           [train, source, requests, meter])
    if set(local) != set(LOCAL):
        raise ValueError('missing independent arm')
    for name, lists in local.items():
        attach(answers, name, lists)

    cases = list(grammar(train, source, observations))
    full = refs['full'].predict(train, cases, source_only=source)
    simple = refs['simple'].predict(train, [(x, clues, {}) for x, clues, _ in cases], source_only=source)
    for x, clues, ranks in cases:
        for t in SLOTS:
            if t == source:
                continue
            key = (x, source, t)
            row = answers[key]
            votes = routes_for(rules, ranks, x, t, (source, clues[source]))
            row.update(grammar=votes['given'], bare=votes['bare'])
            for name in ('full', 'judge', 'supplied_judge'):
                row[name] = pools[name].rank(t, source, votes)
            if row['full'] != full[key] or row['simple'] != simple[key]:
                raise ValueError('independent selector disagreement')
            for name, eligible in [('judge', row['simple']), ('supplied_judge', row['simple'] + row['bare'])]:
                if set(row[name]) != set(eligible) or row[name] != [y for y in full[key] if y in eligible]:
                    raise ValueError('restriction law failed')
    return answers, costs


def evaluate(teaching, keys, groups, evaluation, roster, eval_groups, meter=False):
    from grade import grade
    held = {eval_groups[x] for x in roster}
    if len(roster) != 80 or len(held) != 80 or len(keys) != N or len(set(keys)) != N:
        raise ValueError('invalid dimensions')
    if held & {groups[x] for x in keys}:
        raise ValueError('family overlap')
    train = [(x, teaching[x]) for x in keys]
    seen = {form for _, cells in train for variants in cells for form in variants}
    if any(form in seen for x in roster for variants in evaluation[x] for form in variants):
        raise ValueError('shared realization')
    fitted = fit(teaching, keys, groups)
    predictions, first_costs = {}, {}
    for s in SLOTS:
        observations = [(x, evaluation[x][s][0]) for x in roster]
        rows, costs = predict(train, fitted, s, observations, meter and s == 1)
        if s == 1:
            first_costs = costs
        else:
            for name, stats in costs.items():
                first_costs[name]['score_calls'] += stats['score_calls']
        predictions.update(rows)
    if len(predictions) != 2400:
        raise ValueError('incomplete questions')
    metrics = grade(roster, evaluation, predictions)
    audit = metrics['audit']
    if audit['judge_order_violations'] or any(audit['inventory_violations'].values()):
        raise ValueError('observer audit failed')
    return dict(metrics=metrics, local=first_costs,
                selectors={name: pool.bin_counts() for name, pool in fitted[0].items()})
