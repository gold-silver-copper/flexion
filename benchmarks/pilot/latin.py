"""Source-only audit. No model fitting, raw output, or new split."""
import itertools
import json
import os
import unicodedata
from collections import Counter
from pathlib import Path

from pilot import N, split
from sources import CELLS, PINS, load

A, B = 'LatInfLexi', 'UniMorph'
ENDINGS = ('o', 's', 't', 'mus', 'tis', 'nt')
PATTERNS = {
    'first': ('are', 'o as at amus atis ant'),
    'second': ('ere', 'eo es et emus etis ent'),
    'third': ('ere', 'o is it imus itis unt'),
    'third-io': ('ere', 'io is it imus itis iunt'),
    'fourth': ('ire', 'io is it imus itis iunt'),
}


def conjugation(lemma, cells):
    for name, (ending, spec) in PATTERNS.items():
        if lemma.endswith(ending) and all(lemma[:-3] + tail in forms for tail, forms in
                                         zip(spec.split(), cells[1:], strict=True)):
            return name
    return 'other'


def plain(word):
    return ''.join(c for c in unicodedata.normalize('NFD', word) if not unicodedata.combining(c))


def crosswalk(left, right):
    keys = left.keys() & right.keys()
    slots = range(1, len(CELLS))
    matrix = [[sum(not set(left[k][i]).isdisjoint(right[k][j]) for k in keys)
               for j in slots] for i in slots]
    best = max(sum(row[j] for row, j in zip(matrix, permutation))
               for permutation in itertools.permutations(range(len(ENDINGS))))
    same = sum(row[i] for i, row in enumerate(matrix))
    relaxed = sum(not set(map(plain, left[k][i])).isdisjoint(map(plain, right[k][i]))
                  for k in keys for i in slots)
    return dict(shared=len(keys), cells=len(keys)*6, same=same, best_permutation=best,
                strip_marks=relaxed, matrix=matrix)


def edits(x, forms):
    for y in forms:
        i = 0
        while i < min(len(x), len(y)) and x[i] == y[i]:
            i += 1
        yield x[i:], y[i:]


def rules(tables, teaching):
    return [{edit for x in teaching for edit in edits(x, tables[x][i])}
            for i in range(1, len(CELLS))]


def profile(tables, keys, supports):
    classes, endings = Counter(), Counter()
    proper, alternate, marked = (Counter() for _ in range(3))
    support = {name: Counter() for name in supports}
    for x in keys:
        cells = tables[x]
        classes[conjugation(x, cells)] += 1
        ending = next((e for e in ('are', 'ere', 'ire', 'ri', 're', 'i') if x.endswith(e)), 'other')
        endings[ending] += 1
        for i, forms in enumerate(cells):
            marked[i] += any(not y.isascii() for y in forms)
            alternate[i] += len(forms) > 1
            if i:
                proper[i] += any(y.endswith(ENDINGS[i-1]) for y in forms)
                for name, pool in supports.items():
                    support[name][i] += any(e in pool[i-1] for e in edits(x, forms))
    return dict(count=len(keys), classes=classes, endings=endings, non_ascii=marked,
                multiple=alternate, standard_endings=proper,
                attested_edits={k: sum(v.values()) for k, v in support.items()})


def audit():
    tables, _, links = load('latin')
    teach, dev, _ = split(tables, links)
    supports = {n: rules(t, teach[n][:N]) for n, t in tables.items()}
    a, b = tables[A], tables[B]
    overlap = crosswalk(a, b)
    overlap['shared_plain'] = len(set(map(plain, a)) & set(map(plain, b)))
    overlap['shared_first_singular'] = len({y for t in a.values() for y in t[1]} &
                                          {y for t in b.values() for y in t[1]})
    result = dict(sha=os.environ['GITHUB_SHA'], pins=PINS['latin'], overlap=overlap)
    for name, table in tables.items():
        result[name] = dict(all=profile(table, table, {}), teaching=profile(table, teach[name][:N], {}),
                            development=profile(table, dev[name], supports))
    return result


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    output = audit()
    Path('latin.json').write_text(json.dumps(output, indent=2))
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as summary:
        print('## Latin transfer: source audit\n```json\n' + json.dumps(output, indent=2) + '\n```', file=summary)
