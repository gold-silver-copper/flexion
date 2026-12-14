"""GitHub-hosted SIG23 evaluation. Only counts leave the temporary data home."""
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import unicodedata
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from sig23 import check
from sig23_compare import effects, estimate

PINS = Path('rewrite/baseline-sig23-inputs.sha256')
SOURCE = ('https://raw.githubusercontent.com/sigmorphon/2023InflectionST/'
          'e7f1b325b76b41e9ead998e449b17ec1cf536a9c/part1/data')
FITS = {'full': '', 'dev': '-reduced'}


def plan(scope):
    check(scope in ('afb', 'all'), 'unknown scope')
    files = {}
    for line in PINS.read_text().splitlines():
        match = re.fullmatch(r'([a-f0-9]{64})  ([a-z]{3}(?:_unvoc)?\.(?:trn|dev))', line)
        check(match is not None, 'unexpected name or digest in benchmark pins')
        digest, name = match.groups()
        check(name not in files, 'duplicate benchmark pin')
        files[name] = digest
    codes = sorted({name.split('.')[0] for name in files})
    check(len(codes) == 27 and len(files) == 54 and 'afb' in codes, 'incomplete pins')
    return (codes if scope == 'all' else ['afb']), files


def fetch(home, files):
    cache = home / '.cache/flexion/sigmorphon2023'
    cache.mkdir(parents=True)
    # freeze validates the entire roster. Never clone the upstream repository.
    for name, digest in files.items():
        path = cache / name
        subprocess.run(['curl', '--fail', '--silent', '--show-error', '--retry', '3',
                        '--max-time', '60', '--output', path, f'{SOURCE}/{name}'], check=True)
        check(hashlib.sha256(path.read_bytes()).hexdigest() == digest, 'input digest mismatch')
    return cache


def compare(code, work, phase):
    def read(name):
        result = json.loads((work / f'{code}.{name}.json').read_text())
        check((result['code'], result['phase']) == (code, name), 'wrong report')
        return result

    reference = read(phase)['report']
    rows = reference['rows']
    before, after = (read(model + FITS[phase]) for model in ('ensemble', 'stability'))
    check(len(rows) == 1000, 'incomplete development roster')
    check(before['fit_rows'] == after['fit_rows'] == reference['fit_rows'], 'fit mismatch')
    check(before['covered'] == after['covered'] <= after['available'] <= len(rows),
          'primary coverage drift')
    for result in (before, after):
        correct = sum(y == row['gold'] for y, row in zip(result['answers'], rows, strict=True))
        check(correct == result['correct'], 'incorrect reported total')
    stats, groups = effects((r['key'], a, b, r['gold']) for r, a, b in
                            zip(rows, before['answers'], after['answers'], strict=True))
    # A histogram suffices for whole-key resampling. No key or row order is published.
    histogram = [[net, n, freq] for (net, n), freq in sorted(Counter(groups).items())]
    return dict(stats, primary=before['correct'], stability=after['correct'],
                covered=before['covered'], available=after['available'], histogram=histogram)


def measure(code):
    codes, files = plan('all')
    check(code in codes, 'unknown condition')
    binary = Path('bin/xtask').resolve()
    with tempfile.TemporaryDirectory(dir=os.environ['RUNNER_TEMP']) as temp:
        home = Path(temp)
        work = home / 'reports'
        work.mkdir()
        cache = fetch(home, files)

        def run(phase):
            args = [binary, 'research', 'sig23', phase]
            if phase != 'freeze':
                args.append(code)
            args.append(work)
            if phase == 'predict-stability':
                args.extend([home / 'questions.tsv', home / 'answers.tsv'])
            # Errors from the CLI may include private rows. Report the phase only.
            print(f'{code}: {phase}', flush=True)
            env = dict(HOME=temp, PATH=os.environ['PATH'], CARGO_NET_OFFLINE='true',
                       FLEXION_THREADS='2' if phase == 'predict-stability' else '1')
            subprocess.run(args, check=True, timeout=7200, env=env,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

        run('freeze')
        with ThreadPoolExecutor(max_workers=4) as pool:
            list(pool.map(run, [f'fold{k}' for k in range(5)] + list(FITS)))
            list(pool.map(run, ['ensemble', 'ensemble-reduced', 'stability', 'stability-reduced']))
        fits = {phase: compare(code, work, phase) for phase in FITS}
        if code == 'afb':
            # Retain just the unlabeled questions and the teaching files for replay.
            questions = ['\t'.join(line.split('\t')[:2]) for line in
                         (cache / 'afb.dev').read_text().splitlines()]
            (home / 'questions.tsv').write_text('\n'.join(questions) + '\n')
            expected = json.loads((work / 'afb.stability.json').read_text())['answers']
            for name in files:
                if name != 'afb.trn':
                    (cache / name).unlink()
            for phase in ('full', 'dev', 'ensemble', 'ensemble-reduced', 'stability', 'stability-reduced'):
                (work / f'afb.{phase}.json').unlink()
            roster = work / 'roster.json'
            manifest = json.loads(roster.read_text())
            for condition in manifest.values():
                condition['dev'] = []
            roster.write_text(json.dumps(manifest))
            for k in range(5):
                path = work / f'afb.fold{k}.json'
                fold = json.loads(path.read_text())
                for row in fold['report']['rows']:
                    row['gold'] = 'masked'
                path.write_text(json.dumps(fold))
            run('predict-stability')
            actual = (home / 'answers.tsv').read_text().splitlines()
            check(actual == [unicodedata.normalize('NFC', q) + '\t' + (y or '')
                             for q, y in zip(questions, expected, strict=True)], 'replay mismatch')
    result = dict(sha=os.environ['GITHUB_SHA'], code=code, fits=fits,
                  binary=hashlib.sha256(binary.read_bytes()).hexdigest(),
                  replay_rows=1000 if code == 'afb' else 0)
    Path('metrics').mkdir(exist_ok=True)
    Path(f'metrics/{code}.json').write_text(json.dumps(result, indent=2))
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as summary:
        for phase, row in fits.items():
            print(f"- {code} {phase}: {row['primary']} → {row['stability']} / 1000", file=summary)


def report(scope):
    codes, _ = plan(scope)
    sha = os.environ['GITHUB_SHA']
    records = {}
    for code in codes:
        item = json.loads(Path(f'metrics/{code}.json').read_text())
        check((item['sha'], item['code']) == (sha, code), 'mixed revisions or conditions')
        records[code] = item
    check(len({r['binary'] for r in records.values()}) == 1, 'mixed executables')
    check(records['afb']['replay_rows'] == 1000, 'missing train-only verification')
    output = dict(sha=sha, scope=scope, conditions=records, comparisons={})
    lines = [f'# SIG23 stability: {scope}', '', f'Commit `{sha}` · afb replay: 1,000/1,000',
             '', '| Fit | Witnesses | Plurality | Fix | Break | Rows |', '|---|---:|---:|---:|---:|---:|']
    for phase in FITS:
        totals, groups = Counter(), {}
        for code, item in records.items():
            row = item['fits'][phase]
            totals.update({k: v for k, v in row.items() if k != 'histogram'})
            groups[code] = [(net, n) for net, n, count in row['histogram'] for _ in range(count)]
            check(sum(n for _, n in groups[code]) == row['rows'] == 1000, 'wrong key mass')
            check(sum(net for net, _ in groups[code]) == row['stability'] - row['primary']
                  == row['fix'] - row['break'], 'wrong paired delta')
        lines.append(f"| {phase} | {totals['primary']} | {totals['stability']} | "
                     f"{totals['fix']} | {totals['break']} | {totals['rows']} |")
        result = dict(totals=totals)
        if scope == 'all':
            result['macro27'] = estimate(groups)
            result['macro25'] = estimate({c: v for c, v in groups.items() if not c.startswith('heb')})
        output['comparisons'][phase] = result
    for phase, result in output['comparisons'].items():
        if 'macro27' in result:
            m = result['macro27']
            lines.append(f"\n{phase}: Δ {m['macro']} points, paired 95% {m['keys']}; "
                         f"language sensitivity {m['languages']}; without {m['largest']}: {m['without']}.")
    Path('report.json').write_text(json.dumps(output, indent=2))
    Path('report.md').write_text('\n'.join(lines) + '\n')
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as summary:
        print(Path('report.md').read_text(), file=summary)


if __name__ == '__main__':
    check(os.environ.get('GITHUB_ACTIONS') == 'true' and os.environ.get('RUNNER_ENVIRONMENT') == 'github-hosted',
          'requires a GitHub-hosted Actions runner')
    action, arg = sys.argv[1:]
    if action == 'plan':
        print(json.dumps(plan(arg)[0]))
    elif action == 'measure':
        measure(arg)
    elif action == 'report':
        report(arg)
    else:
        raise SystemExit('unknown SIG23 CI action')
