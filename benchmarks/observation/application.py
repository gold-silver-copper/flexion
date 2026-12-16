"""Synthetic changed caller. Branches are conditional views, not ownership probabilities."""
from collections import Counter
from itertools import product
import json
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'inference'))
import reliability as lab
from owner import Session
from worlds import View, grammar, teach

CITATIONS = ('brem', 'brema')
SLOTS = range(1, 7)


def teaching():
    return [(cells[0][0], cells) for cells in teach()]


def single(model, kind):
    """Do not invent joint semantics for a single-clue interface."""
    def project(x, s, forms):
        if len(forms) > 1:
            raise NotImplementedError('one-report projection only')
        clue = (s, forms[0]) if forms else None
        result = {}
        for t in SLOTS:
            if t == s:
                continue
            if kind == 'grammar':
                items = grammar(View(x, (clue,) if clue else (), target=t))
            else:
                items = model.propose(x, t, clue)
            result[t] = tuple(items)
        return result
    return project


def joint(model):
    def project(x, s, forms):
        # The artificial fixture declares distinct original attestations,
        # not copies. Sorted positions assign local IDs only for this call.
        reports = [(y, .75, str(i)) for i, y in enumerate(forms)]
        offered = sorted({x, x + 'i', x + 'u', x + 'a', *forms})
        response = {}
        for t in SLOTS:
            if t == s:
                continue
            # No-report prior uses the first legal source, not an old edit.
            source = s or (2 if t == 1 else 1)
            distribution, validity, residual = model.infer(x, source, t, reports, offered)
            ranked = tuple(sorted(distribution.items(), key=lambda item: (-item[1], item[0])))
            response[t] = ranked, tuple(sorted(validity.items())), residual
        return response
    return project


def exercise(project):
    app = Session(CITATIONS, project)
    initial = app.view()
    app.add('brema', 3, '?')
    both = app.view()
    if not both['unresolved'] or set(both['branches']) != set(CITATIONS):
        raise ValueError('unresolved branch erased')
    for x in CITATIONS:
        if both['branches'][x] != project(x, 3, ('brema',)):
            raise ValueError('old response drift')
    app.resolve('brema', 3, 'brem')
    expected = {'brem': both['branches']['brem'], 'brema': initial['branches']['brema']}
    if app.view() != dict(unresolved=False, branches=expected):
        raise ValueError('owner projection drift')
    try:
        app.retract('brema', 3, '?')
    except ValueError as error:
        if error.args != ('brema', 3, '?') or app.view()['branches'] != expected:
            raise ValueError('error lost identity or mutated state')
    else:
        raise ValueError('wrong owner accepted')
    app.retract('brema', 3, 'brem')
    if app.view() != initial:
        raise ValueError('failed inverse')
    variants = Session(('skol',), project)
    variants.add('skolu', 2, 'skol')
    variants.add('skoli', 2, 'skol')
    try:
        variants.view()
    except NotImplementedError:
        return 'one-only'
    variants.retract('skolu', 2, 'skol')
    if variants.view()['branches']['skol'] != project('skol', 2, ('skoli',)):
        raise ValueError('variant lost')
    return 'multiple'


def histories():
    actions = [('add', 'skol', 'skol'), ('add', 'skóli', '?'), ('add', 'skóli', 'skol'),
               ('retract', 'skóli', '?'), ('retract', 'skol', 'skol'),
               ('retract', 'skóli', 'skol'), ('resolve', 'skóli', 'skol')]
    names = ('skol', 'skola')
    warm = joint(lab.noisy.Model(teaching()))
    counts = Counter()
    # Use an independent occurrence list; no map or synthetic ID is shared
    # with the implementation. Discard the caller after each trace.
    for sequence in product(actions, repeat=3):
        app = Session(names, warm)
        active = []
        for op, y, owner in sequence:
            old = (y, '?' if op == 'resolve' else owner)
            legal = op == 'add' or old in active
            try:
                getattr(app, op)(y, 2, owner)
            except ValueError as error:
                if legal or error.args != (y, 2, owner):
                    raise ValueError('bad rejection')
                counts['rejected'] += 1
            else:
                if not legal:
                    raise ValueError('illegal edit accepted')
                if op != 'add':
                    active.remove(old)
                if op != 'retract':
                    active.append((y, owner))
                counts['accepted'] += 1
            expected = {}
            for x in names:
                words = tuple(sorted(form for form, who in active if who in ('?', x)))
                expected[x] = joint(lab.noisy.Model(teaching()))(x, 2 if words else None, words)
                counts['branch_checks'] += 1
            if app.view() != dict(unresolved=any(who == '?' for _, who in active), branches=expected):
                raise ValueError('cold replay mismatch')
        counts['histories'] += 1
    return counts


def panels():
    # A viable hand-authored two-way menu, even when the truth is not in
    # the open proposal list. The menu is not a truth oracle for the caller.
    train = teaching()
    engines = dict(joins=lab.joins.Model(train), templates=lab.templates.Model(train),
                   codec=lab.codec.Model(train))
    judges = dict(joins=engines['joins'], templates=engines['templates'],
                  analogy=lab.analogy.Model(train))
    prob = lab.noisy.Model(train)
    rows = Counter()
    for z in ('dari', 'daro'):
        clue = (1, z)
        menu = [z + 'n', 'darun']
        generated = {k: model.propose('dar', 2, clue) for k, model in engines.items()}
        generated['grammar'] = grammar(View('dar', (clue,)))
        for k, proposals in generated.items():
            rows[k + '_reachable'] += sum(y in proposals for y in menu)
        for k, judge in judges.items():
            a, b = (judge.score('dar', 2, clue, y) for y in menu)
            rows[k + '_ties'] += a == b
            rows[k + '_prefer_report'] += a > b
        dist, _, _ = prob.infer('dar', 1, 2, [(z, .75, 'a')], ['dari', 'daro', 'daru'])
        a, b = (dist.get(y, 0) for y in menu)
        rows['noisy_ties'] += a == b
        rows['noisy_prefer_report'] += a > b
    return rows


def run():
    train = teaching()
    scope = {'grammar': exercise(single(None, 'grammar'))}
    for k, build in [('codec', lab.codec.Model), ('templates', lab.templates.Model),
                     ('joins', lab.joins.Model)]:
        scope[k] = exercise(single(build(train), k))
    scope['noisy'] = exercise(joint(lab.noisy.Model(train)))
    return dict(sha=os.environ['GITHUB_SHA'], scope=scope, edits=histories(), panels=panels())


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    result = run()
    Path('application.json').write_text(json.dumps(result, indent=2))
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print('## Changed application · invented inputs only\n', file=out)
        print('Single-clue projections are not joint badges.\n', file=out)
        print('```json\n' + json.dumps(result, indent=2) + '\n```', file=out)
