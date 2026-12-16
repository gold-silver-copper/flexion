"""One-shot controller. No observations, roster IDs or decisions per item leave memory."""
import json
import math
import os
from pathlib import Path
import sys

import roster
import decision_reference
import experiment
import grade

PRIMARY = ('por', 'ara')
EXPECTED = {'por': {'por': 2517}, 'ara': {'ara': 632},
            'french': {'Vlexique': 1389, 'UniMorph': 2124},
            'polish': {'PoliMorf': 6385, 'UniMorph': 88}}


def require(ok):
    if not ok:
        raise ValueError('confirmation contract failed')


def check_track(metrics, independent):
    audit = metrics['audit']
    require(metrics['families'] == 80 and audit['questions'] == 2400)
    require(not audit['judge_order_violations'] and not any(audit['inventory_violations'].values()))
    for kind, n in [('unique', 2400), ('triples', 4800)]:
        all_rows = metrics['overall'][kind]['all']
        require(all_rows['trials'] == n)
        for model in ('simple', 'relation', 'full'):
            require(all_rows['arms'][model]['correct'] == independent[kind][model])
    unique = metrics['overall']['unique']['all']['arms']
    pairs = metrics['overall']['triples']['all']['paired']
    for opponent in ('simple', 'full'):
        a = pairs['relation_minus_' + opponent]
        b = independent[opponent]
        require(all(a[k] == b[k] for k in ('fix', 'break', 'net_without_best')))
        require(a['valid_draws'] == 2000)
        require(a['net'] == a['fix'] - a['break'] and a['lower_bound'] == a['ci'][0])
        require(all(math.isclose(x, y, abs_tol=1e-10, rel_tol=0)
                    for x, y in zip([a['points'], *a['ci']], [b['points'], *b['ci']], strict=True)))
    simple = pairs['relation_minus_simple']
    advance = simple['net'] >= 48 and simple['lower_bound'] > 0 and simple['net_without_best'] > 0
    replace = (advance and pairs['relation_minus_full']['lower_bound'] > -1
               and unique['relation']['correct'] >= max(unique[k]['correct'] for k in ('simple', 'full')))
    require((advance, replace) == (independent['advance'], independent['replace']))
    return dict(advance=advance, replace=replace)


def score(teaching, keys, roots, evaluation, held, eval_roots):
    require(len(keys) == len(set(keys)) == 300 and len(held) == len({eval_roots[x] for x in held}) == 80)
    require(not {roots[x] for x in keys}.intersection(eval_roots[x] for x in held))
    train = [(x, teaching[x]) for x in keys]
    seen = {y for _, cells in train for forms in cells for y in forms}
    require(not any(y in seen for x in held for forms in evaluation[x] for y in forms))
    fitted = experiment.fit(teaching, keys, roots)
    predictions, calls = {}, {}
    for s in range(1, 7):
        observations = [(x, evaluation[x][s][0]) for x in held]
        rows, costs = experiment.predict(train, fitted, s, observations)
        require(set(rows) == {(x, s, t) for x in held for t in range(1, 7) if t != s})
        predictions.update(rows)
        for name, cost in costs.items():
            calls[name] = calls.get(name, 0) + cost['score_calls']
    require(len(predictions) == 2400 and len(set(calls.values())) == 1)
    metrics = grade.grade(held, evaluation, predictions)
    independent = decision_reference.reconstruct(held, evaluation, predictions)
    decision = check_track(metrics, independent)
    return dict(metrics=metrics, decision=decision, local_calls=calls,
                selectors={name: pool.bin_counts() for name, pool in fitted[0].items()})


def decide(tracks):
    expected = {(lang, name) for lang, names in EXPECTED.items() for name in names}
    require(set(tracks) == expected)
    return {gate: all(tracks[lang, lang]['decision'][gate] for lang in PRIMARY)
            for gate in ('advance', 'replace')}


def render(result):
    decision = result['decision']
    lines = [f"## Compatibility confirmation · {result['sha']}", '',
             f"Advance: **{decision['advance']}** · Replacement gate: **{decision['replace']}**", '',
             'Both Portuguese and Arabic required. Other tracks diagnostic only. Paired by family.', '',
             '| Track | Relation minus | Triple fixes/breaks | Δ pp | 95% | Net without best |',
             '|---|---|---:|---:|---|---:|']
    for track, row in result['tracks'].items():
        for model in ('simple', 'full'):
            pair = row['metrics']['overall']['triples']['all']['paired']['relation_minus_' + model]
            lo, hi = pair['ci']
            lines.append(f"| {track} | {model} | {pair['fix']}/{pair['break']} | {pair['points']:+.2f} "
                         f"| [{lo:+.2f}, {hi:+.2f}] | {pair['net_without_best']} |")
    lines.extend(['', '| Track | Model | Unique /2400 | Triples /4800 | Reach /4800 |',
                  '|---|---|---:|---:|---:|'])
    for track, row in result['tracks'].items():
        overall = row['metrics']['overall']
        for arm, counts in overall['triples']['all']['arms'].items():
            correct = overall['unique']['all']['arms'][arm]['correct']
            lines.append(f"| {track} | {arm} | {correct} | {counts['correct']} | {counts['coverage']} |")
    return '\n'.join(lines) + '\n'


def run():
    # Validate every cohort before any scoring. No task data are written to disk.
    cohorts, provenance = {}, {}
    for language, expected in EXPECTED.items():
        sources, groups, fits, audit = roster.prepare(language)
        require(audit['available_components'] == expected and set(fits) == set(expected))
        primary = roster.OLD.get(language, language)
        provenance[language] = audit
        for name, (keys, held) in fits.items():
            cohorts[language, name] = (sources[primary], keys, groups[primary], sources[name], held, groups[name])
    tracks = {key: score(*args) for key, args in cohorts.items()}
    return dict(sha=os.environ['GITHUB_SHA'], primary=PRIMARY, decision=decide(tracks),
                provenance=provenance, tracks={f'{lang}/{name}': row for (lang, name), row in tracks.items()})


if __name__ == '__main__':
    if not (os.environ.get('RUNNER_ENVIRONMENT') == 'github-hosted'
            and os.environ.get('GITHUB_EVENT_NAME') == 'workflow_dispatch'
            and os.environ.get('GITHUB_REF') == 'refs/heads/main'
            and os.environ.get('GITHUB_RUN_ATTEMPT') == '1'
            and os.environ.get('LOCKED_SHA') == os.environ['GITHUB_SHA']):
        raise SystemExit('expected one locked GitHub-hosted main dispatch')
    try:
        result = run()
        text = render(result)
        Path('confirmation.json').write_text(json.dumps(result, allow_nan=False))
        Path('report.md').write_text(text)
    except Exception as error:
        trace = error.__traceback__
        while trace.tb_next:
            trace = trace.tb_next
        print('Confirmation stopped:', type(error).__name__, Path(trace.tb_frame.f_code.co_filename).name,
              trace.tb_lineno, flush=True)
        sys.exit(1)
