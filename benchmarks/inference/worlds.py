"""Invented matched worlds. The scorer has labels; the two predictors do not."""
from dataclasses import dataclass, replace
import json
import os
from pathlib import Path
import subprocess
import sys

from limits import ASK, PASS, F, catalogue, census, dependence

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'lab'))
sys.path.insert(0, str(ROOT / 'pilot'))
from joins import Model, nfd
from sources import CELLS


def teach():
    for x, minority in [('pelor', False), ('gerol', False), ('sunar', False),
                        ('tamik', True), ('nalus', True)]:
        end = 'i' if minority else 'u'
        yield [[x], [x + end], [x + end + 'n'], [x + end + 's'], [x + 'o'], [x + 'e'], [x + 'a']]


@dataclass(frozen=True)
class View:
    citation: str
    history: tuple
    features: tuple = ()
    source: str = 'unverified'
    questions: tuple = (3, 4)
    target: int = 2


def pairs():
    # Every class has slot 2 = slot 1 + n and slot 3 = slot 1 + s.
    # The o class is unattested in slot 1, but all its symbols are familiar.
    for clue in ('dari', 'daro'):
        visible = View('dar', ((1, clue),))
        yield visible, clue + 'n', clue + 's'
        yield visible, 'darun', 'darus'


def grammar(view):
    clue, = view.history or (None,)
    payload = [CELLS, list(teach()), view.citation, view.target, clue]
    proc = subprocess.run(['target/release/examples/lab_challenge'], timeout=60,
                          input=json.dumps(payload).encode(), stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL, check=True)
    return json.loads(proc.stdout)


def answers(view):
    # All arguments are visible. The model is cold for each distinct view.
    s, spelling = view.history[0]
    model = Model([(cells[0][0], cells) for cells in teach()])
    support = model._generate((view.target, 'E', s), nfd(view.citation)).get(nfd(spelling), 0)
    if bool(support) != (spelling == 'dari'):
        raise ValueError('declared witness support not realized')
    return dict(trust=grammar(view), ignore=grammar(replace(view, history=())),
                joins=model.propose(view.citation, view.target, (s, spelling)))


def enforce(records):
    # Check repeated calls, including intentionally illegal submissions. A predictor
    # may not distinguish worlds that were given an identical interface.
    seen = {}
    for view, output in records:
        if seen.setdefault(view, output) != output:
            raise ValueError('indistinguishable requests received different decisions')


def evaluate():
    worlds = list(pairs())
    # Issue exactly one call per distinct visible state, in a fixed order
    # independent of enumeration. No pair index, labels, clock, seed or cache.
    views = sorted({v for v, _, _ in worlds}, key=lambda v: v.history)
    results = {v: answers(v) for v in views}
    enforce([*results.items(), *((v, answers(v)) for v in reversed(views))])
    if len(results) != 2:
        raise ValueError('unexpected view count')
    report = {}
    for view in views:
        block = [(gold, reply) for v, gold, reply in worlds if v == view]
        if len(block) != 2 or len(set(g for g, _ in block)) != 2:
            raise ValueError('not a matched pair')
        arms = results[view]
        arms['keep_both'] = list(dict.fromkeys(arms['ignore'] + arms['trust']))
        rows = {'abstain': dict(attempts=0, loss=str(PASS))}
        for name, candidates in arms.items():
            hits = sum(candidates[:1] == [g] for g, _ in block)
            rows[name] = dict(top=hits, covered=sum(g in candidates for g, _ in block),
                              candidates=len(candidates), attempts=0,
                              loss=str(1-F(hits, len(block)) if candidates else PASS))
        # Ask a fixed distinct principal part, not the target. One response
        # *instead of* the original clue (the old wire takes one observation).
        requested = [(replace(view, history=((3, r),)), g) for g, r in block]
        given = {v: grammar(v) for v in sorted({r for r, _ in requested}, key=lambda r: r.history)}
        losses = [int(given[v][0] != g) if given[v] else PASS for v, g in requested]
        rows['ask'] = dict(top=sum(given[v][:1] == [g] for v, g in requested),
                           covered=sum(g in given[v] for v, g in requested), attempts=len(block),
                           loss=str(ASK + sum(losses) / F(len(block))))
        report['supported' if view.history[0][1] == 'dari' else 'unsupported'] = rows
    return report


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    result = dict(sha=os.environ['GITHUB_SHA'], census=census(), cases=catalogue(),
                  dependence=dependence(), matched=evaluate())
    Path('limits.json').write_text(json.dumps(result, indent=2))
    with Path('limits.md').open('w') as out:
        print('## Finite evidence map · invented worlds only\n', file=out)
        print(result['census'], file=out)
        print('\n|Channel|Forced risk|Optional|Best with questions|First|Minimum separates|', file=out)
        print('|---|---:|---:|---:|---|---|', file=out)
        for name, case in result['cases'].items():
            print(f"|{name}|{case['forced']}|{case['optional']}|{case['optimal']}|{case['first']}|{case['minimum']}|", file=out)
        print('\nMatched judgments /2 per support condition (not accuracy estimates):', file=out)
        for key, rows in result['matched'].items():
            print(f'\n- {key}: {rows}', file=out)
        print('\nPosterior under explicit channel assumptions:', result['dependence'], file=out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('limits.md').read_text(), file=out)
