"""Summarize private `cargo research sig23` reports. Never reads benchmark data."""
import argparse
import json
from collections import Counter, defaultdict
from pathlib import Path
from statistics import fmean


def check(ok, message):
    if not ok:
        raise ValueError(message)


def load(directory, manifest, code, phase):
    data = json.loads((directory / f'{code}.{phase}.json').read_text())
    check((data['code'], data['phase']) == (code, phase), 'wrong condition or phase')
    m = manifest[code]
    check(m['schema'] == 1 and m['code'] == code, 'incompatible roster')
    check(len(m['train']) == len(m['fold']), 'missing fold assignments')
    assignments = dict(zip(m['train'], m['fold']))
    check(all(assignments[k] == f for k, f in zip(m['train'], m['fold'])), 'split key')
    check(not set(m['dev']).intersection(assignments), 'development overlap')
    fold = int(phase[-1]) if phase.startswith('fold') else None
    if fold is None:
        expected = m['dev']
    else:
        expected = [k for k in m['train'] if assignments[k] == fold]
    teaching = [k for k in m['train'] if assignments[k] not in (None, fold)]
    report = data['report']
    check(report['fit_rows'] == len(teaching) and report['fit_keys'] == len(set(teaching)),
          'changed training pool')
    check([r['key'] for r in report['rows']] == expected, 'changed ordered roster')
    return report


def controls(beams, incumbent, vote, candidates):
    """Score only frozen proposals. No labels or per-language settings."""
    rank = [{form: 1/(i+1) for i, (form, _) in enumerate(beam)} for beam in beams]
    winners = {incumbent, *(b[0][0] for b in beams if b)}
    forced = {form: c['forced'] for form, c in candidates.items()
              if c['forced'] and all(isinstance(x, int) for x in c['forced'])}
    scores = {'rank': {f: sum(d.get(f, 0) for d in rank) for f in candidates},
              'forced': {}}
    if vote in forced:
        scale = [max(1, max(column) - min(column)) for column in zip(*forced.values())]
        scores['forced'] = {f: fmean((v-b)/s for v,b,s in zip(values, forced[vote], scale))
                            for f,values in forced.items()}
    for pool, allowed in [('winners', winners), ('union', candidates)]:
        for policy, values in scores.items():
            selected = vote
            if vote in values:
                for f in sorted(values):
                    if f in allowed and values[f] > values[selected]:
                        selected = f
            yield f'{pool}_{policy}', selected


def path_metrics(rows):
    """Target-only diagnostics. Compare within directions, count winning rows once."""
    stats = Counter()
    for row in rows:
        scores = row['maximum']
        if row['loss'] not in ('reachable', 'unknown', 'impossible'):
            check(scores is None, 'unexpected constrained target')
            continue
        stats['absent_rows'] += 1
        if scores is None:
            stats['unscored_rows'] += 1
            continue
        check(len(scores) == len(row['beams']) == 2, 'missing direction')
        won = False
        for direction, (score, beam) in enumerate(zip(scores, row['beams'])):
            if score in ('capped', 'no_path'):
                stats[score] += 1
            elif not isinstance(score, int):
                raise ValueError('invalid constrained score')
            elif not beam:
                stats['no_competitor'] += 1
            else:
                top = max(s for _, s in beam)
                stats['win' if score > top else 'tie' if score == top else 'deficit'] += 1
                won |= score > top
                if score > top and 'pruning' in row:
                    witness = row['pruning'][direction]
                    step, length = witness['step'], witness['length']
                    check(step is not None and step > 0 and length > 0, 'winning path survived')
                    stats['after_end' if step > length else 'first_half' if 2*step <= length
                          else 'second_half'] += 1
        stats['winning_rows'] += won
    return stats


def metrics(rows):
    stats = Counter()
    misses = Counter()
    for row in rows:
        gold = row['gold']
        first = row['answer'] == gold
        check(first == (row['loss'] == 'correct'), 'classification mismatch')
        forward, backward = [[f for f, _ in beam] for beam in row['beams']]
        alternatives = set(row['candidates'])
        check(set(forward + backward) <= alternatives, 'missing beam candidates')
        fixed = {f['repaired'] for f in row['candidates'].values()}
        winners = {row['incumbent'], *forward[:1], *backward[:1]}
        check(row['answer'] is None or row['answer'] in fixed, 'repair replay mismatch')
        stats['rows'] += 1
        stats[row['loss']] += 1
        stats['gap'] += row['answer'] is None
        stats['both_directions'] += bool(forward and backward)
        stats['distinct'] += len(alternatives)
        stats['directional_overlap'] += bool(set(forward).intersection(backward))
        if forward and backward:
            status = 'agreement' if forward[0] == backward[0] else 'disagreement'
            stats[status] += 1
            stats[status + '_errors'] += not first
        for candidate in row['candidates'].values():
            for score in candidate['forced'] or ():
                stats['scored' if isinstance(score, int) else score + '_score'] += 1
        stats['winner_set'] += first or gold in winners
        stats['union'] += first or gold in alternatives
        stats['union_fixed_repair'] += first or gold in fixed
        stats['repair_fixes'] += first and row['pre_repair'] != gold
        for name, proposal in controls(row['beams'], row['incumbent'], row['pre_repair'], row['candidates']):
            changed = proposal != row['pre_repair']
            after = row['candidates'][proposal]['repaired'] if changed else row['answer']
            stats[name + '_changes'] += changed
            stats[name + '_fixes'] += not first and after == gold
            stats[name + '_breaks'] += first and after != gold
        stats['forward_only'] += not first and gold in forward and gold not in backward + row['flat'] + [row['incumbent']]
        stats['backward_only'] += not first and gold in backward and gold not in forward + row['flat'] + [row['incumbent']]
        if not first:
            misses[row['key']] += 1
    check(sum(stats[k] for k in ('correct','repair','alternative','reachable','impossible','unknown'))
          == stats['rows'] and stats['rows'] > 0, 'incomplete loss partition')
    stats['largest_key_errors'] = max(misses.values(), default=0)
    return stats


def strata(rows):
    groups = defaultdict(list)
    for r in rows:
        groups['part', r['part']].append(r)
        groups['unseen character', r['novel']].append(r)
        groups['bundle keys', '0' if not r['support'] else '1-3' if r['support'] <= 3 else '4+'].append(r)
        if r['copy_spans'] is not None:
            copied, spans = r['copy_spans']
            groups['gold edit spans', min(2, spans)].append(r)
            groups['gold copied fraction >= half', 2*copied >= len(r['lemma'])].append(r)
    return {str(k): (len(v), sum(r['loss'] != 'correct' for r in v)) for k,v in groups.items()}


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('directory', type=Path)
    cli.add_argument('phase', choices=['dev', 'paths', 'discovery', *(f'fold{i}' for i in range(5))])
    cli.add_argument('--code', help='one condition only (no macro comparison)')
    args = cli.parse_args()
    manifest = json.loads((args.directory / 'roster.json').read_text())
    check(len(manifest) == 27 and {'heb', 'heb_unvoc'} <= set(manifest), 'incomplete manifest')
    phases = [f'fold{i}' for i in range(5)] if args.phase == 'discovery' else [args.phase]
    results = {}
    for code in ([args.code] if args.code else sorted(manifest)):
        check(code in manifest and code.replace('_','').isalpha(), 'unknown condition')
        reports = [load(args.directory, manifest, code, p) for p in phases]
        rows = [r for report in reports for r in report['rows']]
        stats = metrics(rows)
        results[code] = stats
        print(code, dict(stats))
        if args.phase == 'paths':
            print('absent targets', dict(path_metrics(rows)))
        print('fit keys / rows per key / updates (all, equivalent)',
              [(r['fit_keys'], round(r['fit_rows']/r['fit_keys'], 2), r['updates']) for r in reports])
        print('strata (targets, errors)', strata(rows))
    if not args.code:
        for omitted in (set(), {'heb','heb_unvoc'}):
            selected = [s for c,s in results.items() if c not in omitted]
            print(len(selected), 'macro %', {k:round(100*fmean(s[k]/s['rows'] for s in selected), 4)
                  for k in ('correct', 'winner_set', 'union', 'union_fixed_repair')})


if __name__ == '__main__':
    main()
