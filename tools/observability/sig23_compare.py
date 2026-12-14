"""Paired, aggregate-only report for complete frozen System B runs."""
import argparse
import json
import random
from collections import Counter, defaultdict
from pathlib import Path
from statistics import fmean

from sig23 import check, load, metrics, strata


def effects(pairs):
    by_key = defaultdict(Counter)
    stats = Counter()
    for key, before, after, gold in pairs:
        a, b = before == gold, after == gold
        stats['fix'] += b and not a
        stats['break'] += a and not b
        stats['unchanged'] += before == after
        stats['rows'] += 1
        by_key[key]['net'] += int(b) - int(a)
        by_key[key]['n'] += 1
    return stats, [(v['net'], v['n']) for v in by_key.values()]


def estimate(groups, draws=2000):
    """Keep all rows for a key together, then reweight conditions equally."""
    rng = random.Random(146)

    def points(pairs):
        return 100 * sum(n for n, _ in pairs) / sum(k for _, k in pairs)

    point = {c: points(pairs) for c, pairs in groups.items()}
    keyed = [0.] * draws
    for c, pairs in groups.items():
        if not any(n for n, _ in pairs):
            continue
        for i in range(draws):
            keyed[i] += points(rng.choices(pairs, k=len(pairs))) / len(groups)
    langs = defaultdict(list)
    for c, value in point.items():
        langs['heb' if c == 'heb_unvoc' else c].append(value)
    values = list(langs.values())
    # Both Hebrew conditions are sampled as a single unit, not collapsed to one score.
    resampled = [fmean(v for block in rng.choices(values, k=len(values)) for v in block)
                 for _ in range(draws)]

    def interval(numbers):
        nums = sorted(numbers)
        return [round(nums[max(0, int(draws*p)-1)], 4) for p in (.025, .975)]

    best = max(point, key=point.get)
    return dict(macro=round(fmean(point.values()), 4), keys=interval(keyed),
                languages=interval(resampled), largest=best,
                without=round(fmean(v for c, v in point.items() if c != best), 4))


def question(row):
    return tuple(row[k] for k in ('key', 'lemma', 'part', 'bundle', 'gold'))


def compare(directory, manifest, code, base, arm):
    if arm in ('winners', 'union'):
        report = json.loads((directory / f'{code}.judge.json').read_text())
        check(report['code'] == code, 'judge condition mismatch')
        verdicts = report[arm]['dev']
        check(len(verdicts) == len(base), 'incomplete judge data')
        for row, (key, a, b, gold, raw) in zip(base, verdicts):
            check((key, a, gold) == (row['key'], row['answer'], row['gold']), 'wrong baseline')
            check(b == (raw if row['part'] in report[arm]['allowed'] else a), 'gate mismatch')
        return [v[:4] for v in verdicts], report[arm]['allowed']
    report = load(directory, manifest, code, arm)
    check([question(r) for r in base] == [question(r) for r in report['rows']], 'unmatched target')
    return [(a['key'], a['answer'], b['answer'], a['gold']) for a, b in zip(base, report['rows'])], report['intervention']


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('directory', type=Path)
    cli.add_argument('arms', nargs='*')
    args = cli.parse_args()
    check(set(args.arms) <= {'winners','union','skip','neutral','economical','siblings','expert'}
          and len(set(args.arms)) == len(args.arms), 'invalid or repeated experimental arm')
    manifest = json.loads((args.directory / 'roster.json').read_text())
    check(len(manifest) == 27 and {'heb','heb_unvoc'} <= set(manifest), 'wrong roster')
    comparisons = defaultdict(dict)
    overall, counts = Counter(), defaultdict(Counter)
    totals = defaultdict(Counter)
    for code in sorted(manifest):
        report = load(args.directory, manifest, code, 'dev')
        rows = report['rows']
        m = metrics(rows)
        overall.update(m)
        n, same = report['updates']
        overall.update(updates=n, equivalent=same)
        for group, (length, errors) in strata(rows).items():
            counts[group].update(rows=length, errors=errors)
        for group in ['keys < 500' if report['fit_keys'] < 500 else 'keys >= 500',
                      'forms/key < 15' if report['fit_rows'] < 15*report['fit_keys'] else 'forms/key >= 15']:
            counts[group].update(rows=m['rows'], errors=m['rows']-m['correct'])
        print(code, 'correct/alternative/reachable/unknown/repair/impossible',
              *(m[k] for k in ['correct','alternative','reachable','unknown','repair','impossible']))
        for arm in args.arms:
            pairs, detail = compare(args.directory, manifest, code, rows, arm)
            stats, keys = effects(pairs)
            totals[arm].update(stats)
            comparisons[arm][code] = keys
            print(code, arm, stats['fix'], stats['break'], stats['fix']-stats['break'], detail)
    print('census', dict(overall))
    print('strata', {k:dict(v) for k,v in counts.items()})
    for arm, groups in comparisons.items():
        print(arm, dict(totals[arm]), '27', estimate(groups), '25',
              estimate({k:v for k,v in groups.items() if k not in ('heb','heb_unvoc')}))


if __name__ == '__main__':
    main()
