"""Matched-source and matched-citation contrasts on the frozen Polish pilot."""
import json
import os
from pathlib import Path

from pilot import MODELS, N, paired, predict, questions, split
from sources import CELLS, PINS, load

U, P = 'UniMorph', 'PoliMorf'
ARMS = (U, 'shared UniMorph', 'shared PoliMorf', P)
STEPS = ('restriction', 'forms', 'composition')


def arms(sources, teach, n):
    shared = set(teach[U]) & set(teach[P])
    matched = [x for x in teach[U] if x in shared][:n]
    if len(matched) != n or matched != [x for x in teach[P] if x in shared][:n]:
        raise ValueError('insufficient or inconsistently ordered matched citations')
    return [[(x, sources[name][x]) for x in keys] for name, keys in
            [(U, teach[U][:n]), (U, matched), (P, matched), (P, teach[P][:n])]]


def agreement(left, right):
    overlap = [0] * (len(CELLS) - 1)
    exact = overlap.copy()
    for (x, first), (y, second) in zip(left, right, strict=True):
        if x != y:
            raise ValueError('changed matched citation')
        for i, (a, b) in enumerate(zip(first[1:], second[1:], strict=True)):
            overlap[i] += not set(a).isdisjoint(b)
            exact[i] += set(a) == set(b)
    return dict(any_match=overlap, exact=exact, citations=len(left))


def edit(x, y, context):
    i = 0
    while i < min(len(x), len(y)) and x[i] == y[i]:
        i += 1
    return x[max(0, i-context):i], x[i:], y[i:]


def support(pool, inputs, gold, context):
    seen = {(i, edit(x, y, context)) for x, cells in pool
            for i, forms in enumerate(cells[1:], 1) for y in forms}
    return sum(any((i, edit(x, y, context)) in seen for y in forms)
               for (x, i, _), forms in zip(inputs, gold, strict=True))


def differences(hits):
    result = [paired(name, hits[i], hits[i+1]) for i, name in enumerate(STEPS)]
    total = paired('total', hits[0], hits[-1])
    if sum(d['fix'] - d['loss'] for d in result) != total['fix'] - total['loss']:
        raise ValueError('incomplete decomposition')
    return result + [total]


def analyze(binary):
    sources, _, links = load('polish')
    teach, dev, _ = split(sources, links)
    pools = arms(sources, teach, N)
    report = dict(sha=os.environ['GITHUB_SHA'], sources=PINS['polish'], cells=CELLS[1:],
                  shared=agreement(pools[1], pools[2]), evaluation={})
    targets = {}
    for name in (P, U):
        queries, gold = questions(sources[name], dev[name])
        targets[name] = (queries[::4], gold)
    inputs = [q for bare, _ in targets.values() for q in bare]
    if any(given for _, _, given in inputs):
        raise ValueError('expected lemma only')
    outputs = []
    for label, pool in zip(ARMS, pools, strict=True):
        print('Fitting', label, flush=True)
        outputs.append(predict(binary, pool, inputs))
    offset = 0
    for name, (bare, gold) in targets.items():
        if len(gold) != 480:
            raise ValueError('pilot roster drift')
        metrics = {}
        for model in MODELS:
            hits = [[y in forms for y, forms in zip(result[model]['answers'][offset:offset+len(gold)],
                                                      gold, strict=True)] for result in outputs]
            metrics[model] = dict(correct=dict(zip(ARMS, map(sum, hits))), changes=differences(hits))
        report['evaluation'][name] = dict(rows=len(gold), models=metrics, support={
            arm: {str(k): support(pool, bare, gold, k) for k in (0, 2)}
            for arm, pool in zip(ARMS, pools, strict=True)})
        offset += len(gold)
    return report


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    result = analyze(Path('target/release/xtask'))
    Path('polish.json').write_text(json.dumps(result, indent=2))
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print('## Polish transfer · correct answers out of 480', file=out)
        print('| Evaluation | Model | ' + ' | '.join(ARMS) + ' |', file=out)
        print('|---|---|---:|---:|---:|---:|', file=out)
        for name, evaluation in result['evaluation'].items():
            for model, row in evaluation['models'].items():
                values = ' | '.join(str(row['correct'][arm]) for arm in ARMS)
                print(f'| {name} | {model} | {values} |', file=out)
