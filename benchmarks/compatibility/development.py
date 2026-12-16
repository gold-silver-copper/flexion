"""Only previously measured discovery rosters. No imports from the new intake."""
import json
import os
from pathlib import Path

from experiment import evaluate
from clues import TRACKS
from pilot import N, families, split
from route_deletion import REPLAY
from sources import PINS, load


def development():
    tracks = {}
    for language, names in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        groups = families(sources, links)
        for name in names:
            print('Development:', name, flush=True)
            table, roots = sources[name], groups[name]
            result = evaluate(table, teach[name][:N], roots, table, dev[name], roots, meter=True)
            metrics = result['metrics']
            overall = metrics['overall']
            cells = overall['unique']['all']['arms']
            triples = overall['triples']['all']['arms']
            if (cells['full']['correct'], triples['full']['correct'], triples['grammar']['correct']) != REPLAY[name]:
                raise ValueError('old control did not replay')
            tracks[name] = result
    return tracks


def render(tracks, out):
    print('## Previously exposed development families only · no confirmation\n', file=out)
    print('| Track | Arm | Unique /2400 | Triples /4800 | Reach /4800 |', file=out)
    print('|---|---|---:|---:|---:|', file=out)
    for name, result in tracks.items():
        overall = result['metrics']['overall']
        for arm, row in overall['triples']['all']['arms'].items():
            hits = overall['unique']['all']['arms'][arm]['correct']
            print(f"| {name} | {arm} | {hits} | {row['correct']} | {row['coverage']} |", file=out)
    print('\nLocal scores checked against identical proposal inventories. Relational counts independently reconstructed.', file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    tracks = development()
    Path('development.json').write_text(json.dumps(dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks)))
    with Path('report.md').open('w') as out:
        render(tracks, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
