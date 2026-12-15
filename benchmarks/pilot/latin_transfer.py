"""Post-pilot attribution and a separate LatInfLexi-only mapping intervention."""
import csv
import io
import json
import os
from collections import defaultdict
from pathlib import Path

from latin import A, B, crosswalk, profile, rules
from pilot import MODELS, N, families, order, paired, predict, questions, split
from sources import PINS, SLOTS, fetch, load, tables

PASSIVE = ('or', ('ris', 're'), 'tur', 'mur', 'mini', 'ntur')


def passive_pattern(cells):
    return all(any(y.endswith(tail) for y in forms)
               for forms, tail in zip(cells[1:], PASSIVE, strict=True))


def defective(raw):
    """Inspect the matched passive cells for lexemes with all seven active cells defective."""
    active = ['prs.act.inf'] + [f'prs.act.ind.{p}.{n}' for p, n in SLOTS]
    slots = {tag.replace('.act.', '.pass.'): i for i, tag in enumerate(active)}
    missing, observed = defaultdict(set), set()
    rows = []
    for r in csv.DictReader(io.TextIOWrapper(io.BytesIO(raw), encoding='utf-8-sig')):
        tag, lexeme, form = r['cell'], r['lexeme'], r['orth_form']
        if tag in active:
            if form == '#DEF#':
                missing[lexeme].add(tag)
            elif form:
                observed.add(lexeme)
        if tag in slots:
            rows.append((lexeme, slots[tag], form))
    ids = {k for k, v in missing.items() if len(v) == len(active)} - observed
    paradigms, _, _ = tables((r for r in rows if r[0] in ids), 'latin')
    return len(ids), paradigms


def restore(eligible, n, dose):
    initial = eligible[:n]
    fixed = [x for x in initial if not x.endswith('i')]
    changed = [x for x in initial if x.endswith('i')]
    if not 0 <= dose <= len(changed):
        raise ValueError('dose outside original training pool')
    replacements = [x for x in eligible[n:] if not x.endswith('i')]
    selection = fixed + changed[:dose] + replacements[:len(changed)-dose]
    if len(set(selection)) != n:
        raise ValueError('not enough independent training replacements')
    return sorted(selection, key=lambda x: order('lemma', x))


def score(binary, train, inputs, gold, groups):
    result = predict(binary, train, inputs)
    scores = {}
    for m in MODELS:
        matches = [y in forms for y, forms in zip(result[m]['answers'], gold, strict=True)]
        scores[m] = {name: [hit for hit, bucket in zip(matches, groups, strict=True) if bucket == name]
                     for name in ('i', 'other')}
    return scores


def mapping_pools(sources, teaching, passive, n):
    additions = {x: p for x, p in passive.items() if x not in sources[A]}
    # All the original dev families, not just the scored sample, remain reserved.
    groups = families({**sources, 'passive': additions}, [])
    excluded = {groups[name][x] for name, table in sources.items()
                for x in table.keys() - set(teaching[name])}
    active = {x: p for x, p in sources[A].items() if groups[A][x] not in excluded}
    extra = {x: p for x, p in additions.items() if groups['passive'][x] not in excluded}
    pools = {}
    for name, source in [('original', active), ('mapped', {**active, **extra})]:
        keys = sorted(source, key=lambda x: order('lemma', x))[:n]
        if len(keys) != n or any(groups[A if x in active else 'passive'][x] in excluded for x in keys):
            raise ValueError('insufficient or overlapping mapping pool')
        pools[name] = [(x, source[x]) for x in keys]
    audit = dict(eligible=len(extra), collisions=len(passive)-len(additions),
                 quarantined=len(teaching[A])-len(active),
                 replacements=sum(x in extra for x, _ in pools['mapped']))
    return pools, audit


def mapping_test(binary, sources, teaching, dev, passive):
    pools, counts = mapping_pools(sources, teaching, passive, N)
    results = {}
    for name, table in sources.items():
        queries, gold = questions(table, dev[name])
        bare = queries[::4]
        groups = ['i' if q[0].endswith('i') else 'other' for q in bare]
        arms = [score(binary, pools[arm], bare, gold, groups) for arm in ('original', 'mapped')]
        results[name] = {}
        for model in MODELS:
            before, after = [arm[model] for arm in arms]
            report = {}
            for subset in ('i', 'other', 'all'):
                a, b = [v['i'] + v['other'] if subset == 'all' else v[subset] for v in (before, after)]
                if a:
                    report[subset] = dict(paired('mapped vs original', a, b),
                                          rows=len(a), original=sum(a), mapped=sum(b))
            results[name][model] = report
    return dict(counts=counts, results=results)


def analyze(binary):
    sources, _, links = load('latin')
    teaching, dev, _ = split(sources, links)
    supports = {n: rules(t, teaching[n][:N]) for n, t in sources.items()}
    uni = sources[B]
    audit = {}
    for name, xs in [('all', uni), ('train', teaching[B][:N]), ('dev', dev[B])]:
        for ending in ('i', 'other'):
            part = [x for x in xs if x.endswith('i') == (ending == 'i')]
            audit[f'{name}-{ending}'] = dict(count=len(part), passive=sum(passive_pattern(uni[x]) for x in part),
                                             edits=profile(uni, part, supports)['attested_edits'])
    absent, passive = defective(fetch(PINS['latin'][A]))
    audit['defective_active'] = absent
    audit['complete_passive'] = len(passive)
    audit['passive_alignment'] = crosswalk(passive, uni)
    print('Source counts:', audit, flush=True)

    inputs, gold = questions(uni, dev[B])
    bare = inputs[::4]
    groups = ['i' if q[0].endswith('i') else 'other' for q in bare]
    if len(bare) != 480 or any(q[2] for q in bare):
        raise ValueError('pilot target drift')
    dose = audit['train-i']['count']
    runs = {A: [(x, sources[A][x]) for x in teaching[A][:N]]}
    for k in (0, 1, 4, 16, 64, dose):
        names = restore(teaching[B], N, k)
        if k == dose and names != teaching[B][:N]:
            raise ValueError('training order drift')
        runs[str(k)] = [(x, uni[x]) for x in names]
    scores = {}
    for label, train in runs.items():
        print('Replaying', label, flush=True)
        scores[label] = score(binary, train, bare, gold, groups)
    counts = {label: {m: {g: sum(values) for g, values in buckets.items()}
                      for m, buckets in methods.items()} for label, methods in scores.items()}
    comparisons = {f'{m}-{group}': [paired(f'{str(dose)} vs {control}', scores[control][m][group],
                                           scores[str(dose)][m][group]) for control in (A, '0')]
                   for m in MODELS for group in ('i', 'other')}
    return dict(sha=os.environ['GITHUB_SHA'], pins=PINS['latin'], audit=audit,
                scores=counts, comparisons=comparisons,
                mapping=mapping_test(binary, sources, teaching, dev, passive))


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    result = analyze(Path('target/release/xtask'))
    Path('transfer.json').write_text(json.dumps(result, indent=2))
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as output:
        print('## Latin attribution: number correct on UniMorph development', file=output)
        print('| Teaching pool | Model | i-ending | Other | Total |', file=output)
        print('|---|---|---:|---:|---:|', file=output)
        for label, methods in result['scores'].items():
            for m, row in methods.items():
                print(f"| {label} | {m} | {row['i']} | {row['other']} | {sum(row.values())} |", file=output)
        print('\nNumeric teaching pools: number of i-ending infinitives among 300 UniMorph verbs.', file=output)
        print('\n## LatInfLexi-only mapping intervention', file=output)
        print(result['mapping']['counts'], file=output)
        print('\n| Evaluation | Model | Original | Mapped | Rows | Δ pp | 95% paired |', file=output)
        print('|---|---|---:|---:|---:|---:|---|', file=output)
        for source, models in result['mapping']['results'].items():
            for model, subsets in models.items():
                r = subsets['all']
                lo, hi = r['ci']
                print(f"| {source} | {model} | {r['original']} | {r['mapped']} | {r['rows']} "
                      f"| {r['points']:+.2f} | [{lo:+.2f}, {hi:+.2f}] |", file=output)
