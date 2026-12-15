"""Frozen family-disjoint discovery experiment. Never persist a prediction."""
import hashlib
import json
import os
import random
import subprocess
import sys
from pathlib import Path

from sources import CELLS, PINS, load

SEED = 'flexion-pilot-v1'
N = 300
PHON = 'Vlexique-phon'
MODELS = ('suffix', 'flexion', 'ensemble')


def order(domain, item):
    return hashlib.sha256(f'{SEED}:{domain}:{item}'.encode()).digest()


def families(sources, links):
    """Group citations across lexicons, keeping sound and spelling keys separate."""
    parents = {}

    def find(x):
        parents.setdefault(x, x)
        while x != parents[x]:
            parents[x] = parents[parents[x]]
            x = parents[x]
        return x

    def join(x, y):
        left, right = sorted((find(x), find(y)))
        parents[right] = left

    seen = {}
    for name, tables in sources.items():
        for lemma, cells in tables.items():
            key = (name == PHON, lemma)
            for forms in cells:
                for form in forms:
                    join(key, seen.setdefault((key[0], form), key))
    for sound, lemma in parents:
        for i in range(1, len(lemma) - 3):
            suffix = (sound, lemma[i:])
            if suffix in parents:
                join((sound, lemma), suffix)
    for orth, sound in links:
        join((False, orth), (True, sound))
    return {name: {lemma: find((name == PHON, lemma)) for lemma in tables}
            for name, tables in sources.items()}


def split(sources, links):
    groups = families(sources, links)
    roots = {key for group in groups.values() for key in group.values()}
    held = set(sorted(roots, key=lambda k: order('split', k))[::5])
    teach, evaluate = {}, {}
    for name, group in groups.items():
        by_family = {}
        teach[name] = []
        for lemma in sorted(group, key=lambda x: order('lemma', x)):
            if group[lemma] in held:
                by_family.setdefault(group[lemma], lemma)
            else:
                teach[name].append(lemma)
        chosen = sorted(by_family, key=lambda k: order('evaluate', k))[:80]
        evaluate[name] = [by_family[k] for k in chosen]
        if len(chosen) < 30 or len(teach[name]) < N:
            raise ValueError(f'{name}: insufficient families ({len(chosen)}) or training lemmas ({len(teach[name])})')
    training_roots = {groups[n][x] for n in teach for x in teach[n]}
    eval_roots = {groups[n][x] for n in evaluate for x in evaluate[n]}
    if training_roots & eval_roots:
        raise ValueError('family overlap')
    return teach, evaluate, len(roots)


def questions(tables, lemmas):
    queries, gold = [], []
    for lemma in lemmas:
        cells = tables[lemma]
        for target in range(1, len(CELLS)):
            rest = [i for i in range(1, len(CELLS)) if i != target]
            rest.sort(key=lambda i: order('given', (lemma, target, i)))
            for k in range(4):
                queries.append((lemma, target, [(i, cells[i][0]) for i in rest[:k]]))
            gold.append(cells[target])
    return queries, gold


def paired(name, before, after):
    differences = [int(b) - int(a) for a, b in zip(before, after, strict=True)]
    width = len(CELLS) - 1
    if not differences or len(differences) % width:
        raise ValueError('incomplete blocks')
    blocks = [sum(differences[i:i+width]) for i in range(0, len(differences), width)]
    rng = random.Random(SEED)
    scale = 100 / len(differences)
    draws = sorted(sum(rng.choices(blocks, k=len(blocks))) for _ in range(2000))
    return dict(name=name, fix=differences.count(1), loss=differences.count(-1),
                points=sum(blocks)*scale, ci=[draws[49]*scale, draws[1949]*scale])


def pools(sources, teach, primary):
    for name, lemmas in teach.items():
        yield name, [(x, sources[name][x]) for x in lemmas[:N]]
    # Alternate selections, skipping duplicate citation keys in the pooled sample.
    mixed = {}
    streams = {n: iter(teach[n]) for n in (primary, 'UniMorph')}
    for _ in range(N // 2):
        for name, stream in streams.items():
            x = next(x for x in stream if x not in mixed)
            mixed[x] = sources[name][x]
    yield 'combined', sorted(mixed.items(), key=lambda p: order('lemma', p[0]))


def predict(binary, train, inputs):
    # Only the permitted principal parts enter the learner. Keep stderr private:
    # a parser error or panic could contain an input string.
    proc = subprocess.run([binary, 'research', 'pilot'], timeout=1800,
                          input=json.dumps([CELLS, train, inputs]).encode(),
                          stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                          env=dict(FLEXION_THREADS='1', CARGO_NET_OFFLINE='true', PATH=os.environ['PATH']))
    if proc.returncode:
        raise RuntimeError(f'pilot process failed ({proc.returncode})')
    result = json.loads(proc.stdout)
    for model in MODELS:
        if len(result[model]['answers']) != len(inputs):
            raise ValueError('incomplete predictions')
    return result


def experiment(language, binary):
    sources, audit, links = load(language)
    primary = next(n for n in sources if n not in ('UniMorph', PHON))
    audit['shared_citations'] = len(sources[primary].keys() & sources['UniMorph'].keys())
    print(language, audit, flush=True)
    teach, evaluate, audit['components'] = split(sources, links)
    targets = {n: questions(sources[n], lemmas) for n, lemmas in evaluate.items()}
    runs, hits = {}, {}
    for name, train in pools(sources, teach, primary):
        print(f'{language}: fitting {name}', flush=True)
        tests = [n for n in targets if (n == PHON) == (name == PHON)]
        inputs = [q for n in tests for q in targets[n][0]]
        result = predict(binary, train, inputs)
        size = {model: result[model]['size'] for model in MODELS}
        offset = 0
        for test in tests:
            queries, gold = targets[test]
            counts, comparisons = {}, []
            for model in MODELS:
                answers = result[model]['answers'][offset:offset+len(queries)]
                if model != 'flexion' and any(answers[k::4] != answers[::4] for k in range(1, 4)):
                    raise ValueError('lemma-only control depends on revealed forms')
                levels = [[y in forms for y, forms in zip(answers[k::4], gold, strict=True)]
                          for k in range(4)]
                counts[model] = list(map(sum, levels))
                hits[name, test, model] = levels[0]
                if model == 'flexion':
                    comparisons.append(paired('Flexion − suffix', hits[name, test, 'suffix'], levels[0]))
                    for k in range(1, 4):
                        comparisons.append(paired(f'F{k} − F0', levels[0], levels[k]))
                if model == 'ensemble':
                    comparisons.append(paired('ensemble − Flexion', hits[name, test, 'flexion'], levels[0]))
            offset += len(queries)
            copies = [sum(any(y in forms for _, y in given) for (_, _, given), forms in
                          zip(queries[k::4], gold, strict=True)) for k in range(4)]
            runs[name, test] = dict(train=name, eval=test, rows=len(gold), families=len(evaluate[test]),
                                    train_count=len(train), size=size, scores=counts,
                                    given_matches_target=copies, comparisons=comparisons)
    for (name, test), run in runs.items():
        if name != test:
            for model in MODELS:
                run['comparisons'].append(paired(f'{model}: {name} − in-source',
                                                 hits[test, test, model], hits[name, test, model]))
    return dict(language=language, sha=os.environ['GITHUB_SHA'], audit=audit, seed=SEED,
                datasets=PINS[language], executable=hashlib.sha256(binary.read_bytes()).hexdigest(),
                runs=list(runs.values()))


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    language = sys.argv[1]
    metrics = experiment(language, Path('bin/xtask'))
    Path('metrics').mkdir(exist_ok=True)
    Path(f'metrics/{language}.json').write_text(json.dumps(metrics, indent=2, allow_nan=False))
