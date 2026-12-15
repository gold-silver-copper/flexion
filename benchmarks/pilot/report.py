"""Render the hosted morphology pilot from public aggregate metrics only."""

import csv
import json
import math
import os
from html import escape
from pathlib import Path

SOURCES = {'latin': 'LatInfLexi', 'french': 'Vlexique', 'polish': 'PoliMorf'}
MODELS = ('flexion', 'suffix', 'ensemble')
OUT = Path('report')


def load(language, sha):
    data = json.loads(Path(f'metrics/{language}.json').read_text())
    if data['language'].lower() != language or data['sha'] != sha:
        raise ValueError(f'{language}: wrong language or revision')
    if not isinstance(data['audit'], dict) or not isinstance(data['runs'], list):
        raise ValueError(f'{language}: invalid audit or runs')
    seen = set()
    for index, run in enumerate(data['runs']):
        where = f'{language} run {index + 1}'
        for field in ('rows', 'families', 'train_count'):
            if type(run[field]) is not int or run[field] <= 0:
                raise ValueError(f'{where}: invalid {field}')
        key = (run['train'].lower(), run['eval'].lower(), run['train_count'])
        if not key[0] or not key[1] or key in seen:
            raise ValueError(f'{where}: missing or duplicate run identifier')
        seen.add(key)
        for model in MODELS:
            scores = run['scores'][model]
            if not isinstance(scores, list) or len(scores) != 4 or not all(
                type(n) is int and 0 <= n <= run['rows'] for n in scores
            ):
                raise ValueError(f'{where}: invalid {model} correct counts')
            if model != 'flexion' and len(set(scores)) != 1:
                raise ValueError(f'{where}: {model} is not a fixed control')
            if model != 'ensemble':
                size = run['size'][model]['json_bytes']
                if type(size) is not int or size <= 0:
                    raise ValueError(f'{where}: invalid {model} grammar size')
        if not run['comparisons']:
            raise ValueError(f'{where}: missing comparisons')
        for comparison in run['comparisons']:
            low, high = comparison['ci']
            if not all(map(math.isfinite, (low, high, comparison['points']))) or low > high:
                raise ValueError(f'{where}: invalid paired interval')

    source = SOURCES[language].lower()
    required = {'unimorph', source}
    trains = required | {'combined'}
    missing = {(train, test, 300) for train in trains for test in required} - seen
    if language == 'french' and ('vlexique-phon', 'vlexique-phon', 300) not in seen:
        raise ValueError('missing phonological comparison')
    if missing:
        raise ValueError(f'{language}: missing runs {sorted(missing)}')
    data['runs'].sort(key=lambda r: (r['train'], r['eval'], r['train_count']))
    return data


def label(value):
    return escape(value).replace('|', '&#124;')


def tables(language, runs):
    yield f'## {language.title()}\n'
    yield '| Train → evaluation | Train n | Families | Rows | F0 | F1 | F2 | F3 | Suffix | Ensemble |'
    yield '|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|'
    for r in runs:
        scores = r['scores']
        counts = [*scores['flexion'], scores['suffix'][0], scores['ensemble'][0]]
        values = ' | '.join(f"{100 * n / r['rows']:.2f}" for n in counts)
        yield (f"| {label(r['train'])} → {label(r['eval'])} | {r['train_count']:,} | "
               f"{r['families']:,} | {r['rows']:,} | {values} |")

    yield '\n### Paired differences\n'
    yield '| Train → evaluation | Train n | Comparison | Fixes | Losses | Δ pp | 95% CI (pp) |'
    yield '|---|---:|---|---:|---:|---:|---:|'
    for r in runs:
        for c in r['comparisons']:
            low, high = c['ci']
            yield (f"| {label(r['train'])} → {label(r['eval'])} | {r['train_count']:,} | "
                   f"{label(c['name'])} | {c['fix']:,} | {c['loss']:,} | "
                   f"{c['points']:+.2f} | [{low:+.2f}, {high:+.2f}] |")

    yield '\n### Inference grammar size\n'
    yield '| Train → evaluation | Train n | Flexion (JSON bytes) | Suffix (JSON bytes) |'
    yield '|---|---:|---:|---:|'
    for r in runs:
        size = r['size']
        yield (f"| {label(r['train'])} → {label(r['eval'])} | {r['train_count']:,} | "
               f"{size['flexion']['json_bytes']:,} | {size['suffix']['json_bytes']:,} |")
    yield ''


def chart(data, *, sizes):
    panels = [(f"{language.title()} · {r['train']} → {r['eval']} · n={r['train_count']}", r)
              for language, metrics in data.items() for r in metrics['runs']]
    names = ('Flexion', 'Suffix') if sizes else ('Flexion', 'Suffix', 'Ensemble')
    colors = ('#005c99', '#b33f00', '#018167')
    heading = 'Inference grammar · JSON bytes' if sizes else 'Learning curves · accuracy (%)'
    width = 520
    height = 105 + (62 * len(panels) if sizes else 260 * math.ceil(len(panels) / 2))
    svg = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {2 * width} {height}" '
           'font-family="sans-serif" font-size="14" fill="#172033">',
           f'<title>{heading}</title><rect width="100%" height="100%" fill="white"/>',
           f'<text x="20" y="30" font-size="22" font-weight="bold">{heading}</text>',
           '<text x="20" y="55">Training → evaluation · n = training lemmas · ' +
           ('Shared byte scale' if sizes else 'Horizontal axis: number of supplied principal cells') + '</text>']
    for i, name in enumerate(names):
        svg.append(f'<text x="{20 + 150*i}" y="82" fill="{colors[i]}" font-weight="bold">● {name}</text>')
    if sizes:
        top = max(r['size'][m]['json_bytes'] for _, r in panels for m in MODELS[:2])
        for index, (title, r) in enumerate(panels):
            y = 105 + 62 * index
            svg.append(f'<text x="20" y="{y+22}">{escape(title)}</text>')
            for i, model in enumerate(MODELS[:2]):
                value = r['size'][model]['json_bytes']
                length = 475 * value / top
                row = y + i * 21
                svg.append(f'<rect x="440" y="{row}" width="{length}" height="15" fill="{colors[i]}"/>')
                svg.append(f'<text x="{448+length}" y="{row+13}">{value:,}</text>')
        return '\n'.join([*svg, '</svg>', ''])

    for index, (title, r) in enumerate(panels):
        svg.append(f'<g transform="translate({index%2 * width} {105 + index//2 * 260})">')
        svg.append(f'<text x="20" y="18" font-size="16" font-weight="bold">{escape(title)}</text>')
        for tick in range(5):
            y = 205 - tick * 40
            svg.append(f'<path d="M95 {y} H{width-20}" stroke="#d9e1ea"/>')
            svg.append(f'<text x="88" y="{y+5}" text-anchor="end">{25*tick}</text>')
        xs = (100, 230, 360, 490)
        for count, x in enumerate(xs):
            svg.append(f'<text x="{x}" y="229" text-anchor="middle">{count}</text>')
        for i, model in enumerate(MODELS):
            values = [100 * n / r['rows'] for n in r['scores'][model]]
            points = [(x, 205 - value * 1.6) for x, value in zip(xs, values)]
            line = ' '.join(f'{x},{y}' for x, y in points)
            dash = ('', ' stroke-dasharray="8 6"', ' stroke-dasharray="2 5"')[i]
            svg.append(f'<polyline points="{line}" fill="none" stroke="{colors[i]}" stroke-width="2"{dash}/>')
            for (x, y), value in zip(points, values):
                text = f'{value:.2f}%'
                svg.append(f'<circle cx="{x}" cy="{y}" r="4" fill="{colors[i]}"><title>{names[i]}: {text}</title></circle>')
        svg.append('</g>')
    return '\n'.join([*svg, '</svg>', ''])


def main():
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    sha = os.environ['GITHUB_SHA']
    data = {language: load(language, sha) for language in SOURCES}
    if len({m['executable'] for m in data.values()}) != 1:
        raise ValueError('different executables across languages')
    markdown = ['# Morphology pilot', '', f'Revision: `{sha}`', '',
                'Development only. Family groups are conservative spelling proxies, not verified etymologies. '
                'See README.md for licenses, source ancestry and the frozen protocol.', '',
                'Accuracy (% of evaluation rows). F0–F3: Flexion with 0–3 known principal cells. '
                'Suffix and ensemble are fixed lemma-only controls.', '',
                'Descriptive paired percentile intervals use 2,000 family resamples. '
                'Sizes measure compact inference JSON, not memory. '
                'No directly comparable byte count is available for the ensemble.', '']
    for language, metrics in data.items():
        markdown.extend(tables(language, metrics['runs']))
    OUT.mkdir(exist_ok=True)
    (OUT / 'report.md').write_text('\n'.join(markdown))
    (OUT / 'report.json').write_text(json.dumps({'sha': sha, 'languages': data}, indent=2, allow_nan=False) + '\n')
    (OUT / 'learning-curves.svg').write_text(chart(data, sizes=False))
    (OUT / 'grammar-size.svg').write_text(chart(data, sizes=True))
    with (OUT / 'per-language.csv').open('w', newline='') as stream:
        writer = csv.writer(stream)
        fields = ('train', 'eval', 'train_count', 'families', 'rows')
        writer.writerow(['sha', 'language', *fields, 'model', 'known_cells', 'correct', 'accuracy_pct', 'json_bytes'])
        for language, metrics in data.items():
            for r in metrics['runs']:
                for model in MODELS:
                    size = '' if model == 'ensemble' else r['size'][model]['json_bytes']
                    for k, n in enumerate(r['scores'][model]):
                        writer.writerow([sha, language, *(r[f] for f in fields), model, k, n, 100*n/r['rows'], size])


if __name__ == '__main__':
    main()
