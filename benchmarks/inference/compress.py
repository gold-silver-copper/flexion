"""Lossless and predictive lengths on the exposed discovery stream only."""
from collections import Counter, defaultdict
import json
import os
from pathlib import Path
import sys

import codec
from evidence_code import sweep

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / 'pilot'))
from clues import TRACKS
from pilot import N, split
from sources import PINS, load


class Context:
    """Within-word order-three byte contexts; no external vocabulary."""
    def __init__(self):
        self.counts = defaultdict(Counter)

    def spelling(self, cell, writer=None, reader=None, text=None):
        if writer:
            raw = text.encode('utf-8')
            n = len(raw)
            writer.gamma(n, 'count_bits')
        else:
            n = reader.gamma()
        prefix = bytearray()
        for i in range(n):
            counts = self.counts[cell, bytes(prefix[-3:])]
            order = sorted(counts, key=lambda b: (-counts[b], b))
            if writer:
                byte = raw[i]
                if byte in counts:
                    writer.put('1', 'assignment_bits')
                    writer.gamma(order.index(byte) + 1, 'assignment_bits')
                else:
                    writer.put('0' + format(byte, '08b'), 'literal_bits')
            elif reader.bit() == '1':
                rank = reader.gamma()
                if rank > len(order):
                    raise ValueError('unknown byte rank')
                byte = order[rank-1]
            else:
                byte = int(reader.take(8), 2)
                if byte in counts:
                    raise ValueError('unnecessary escape')
            prefix.append(byte)
            counts[byte] += 1
        return prefix.decode('utf-8')


def byte_code(rows, boundary):
    w, model = codec._W(), Context()
    w.put('11', 'header_bits')
    w.gamma(boundary + 1, 'header_bits')
    w.gamma(len(rows) + 1, 'header_bits')
    prefix = w.n
    for i, (x, cells) in enumerate(rows):
        model.spelling(0, writer=w, text=x)
        for cell, variants in enumerate(cells[1:], 1):
            w.gamma(len(variants), 'count_bits')
            for y in variants:
                model.spelling(cell, writer=w, text=y)
        if i + 1 == boundary:
            prefix = w.n
    cost = dict(w.c, total_bits=w.n, prefix_bits=prefix, tail_bits=w.n-prefix,
                contexts=len(model.counts), edges=sum(map(len, model.counts.values())))
    return ''.join(w.parts), cost


def decode(bits):
    if bits[:2] != '11':
        return codec.decode(bits)
    r, model = codec._R(bits), Context()
    r.take(2)
    boundary, n = r.gamma()-1, r.gamma()-1
    if boundary > n:
        raise ValueError('invalid boundary')
    rows = []
    for _ in range(n):
        x = model.spelling(0, reader=r)
        cells = [[x]]
        for cell in range(1, 7):
            cells.append([model.spelling(cell, reader=r) for _ in range(r.gamma())])
        rows.append((x, cells))
    if r.i != len(bits):
        raise ValueError('trailing bits')
    return rows


def measure(rows, boundary):
    result = {}
    for mode in (*codec.MODES, 'context'):
        bits, c = byte_code(rows, boundary) if mode == 'context' else codec._run(rows, mode, boundary)
        if decode(bits) != rows or len(bits) != c['total_bits'] or len(bits) != sum(c[k] for k in codec.BIT_KEYS):
            raise ValueError('round trip or bit account failed')
        if len(bits) != c['prefix_bits'] + c['tail_bits'] or c.get('copies', 0):
            raise ValueError('unexpected stream boundary or copy')
        result[mode] = c
    result['wins'] = all(result['sharing']['tail_bits'] * 100 <= result[k]['tail_bits'] * 99
                         for k in ('literal', 'context'))
    result['retained_rows'] = len(rows)
    result['retained_form_bytes'] = sum(len(y.encode()) for _, cells in rows for forms in cells for y in forms)
    return result


def top_switch():
    def item(i, end):
        x = f'root{i}'
        return x, [[x]] + [[x + end] for _ in range(6)]
    base = [item(i, 'u') for i in range(10)]
    for m in range(1, 14):
        for copied in (False, True):
            tail = [item(10 if copied else 10 + j, 'i') for j in range(m)]
            model = codec.Model(base + tail)
            expected = 'i' if m > 10 and not copied else 'u'
            if model.propose('new', 1)[:1] != ['new' + expected]:
                raise ValueError('unexpected productivity switch')
    return dict(cases=26, independent_threshold=11, copies_flipped=False)


def evaluate():
    tracks = {}
    for language, names in TRACKS.items():
        sources, _, links = load(language)
        teach, dev, _ = split(sources, links)
        for name in names:
            keys = teach[name][:N] + dev[name]
            if len(keys) != 380 or len(set(keys)) != 380:
                raise ValueError('wrong discovery stream')
            tracks[name] = measure([(x, sources[name][x]) for x in keys], N)
    return dict(sha=os.environ['GITHUB_SHA'], pins=PINS, tracks=tracks, evidence=sweep(), switch=top_switch(),
                advance=all(row['wins'] for row in tracks.values()),
                implementation_bytes={f: (HERE/f).stat().st_size for f in ('codec.py', 'compress.py', 'evidence_code.py')})


def render(result, out):
    print('## Decodable streams · old development only\n', file=out)
    print('| Track | Code | Prefix bits incl header | Next 80 bits | Total bits | Prior hits /480 |', file=out)
    print('|---|---|---:|---:|---:|---:|', file=out)
    for name, row in result['tracks'].items():
        for mode in (*codec.MODES, 'context'):
            c = row[mode]
            hits = c['tail_hits'] if mode in ('sharing', 'frozen') else '—'
            print(f"| {name} | {mode} | {c['prefix_bits']} | {c['tail_bits']} | {c['total_bits']} | {hits} |", file=out)
    print('\nSharing saves ≥1% vs both controls on every tail:', result['advance'], file=out)
    print('\nFinite evidence code:', result['evidence'], file=out)
    print('\nOpen-code switch:', result['switch'], file=out)
    print('\nImplementation source bytes, not message bits:', result['implementation_bytes'], file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    try:
        result = evaluate()
    except Exception as error:
        tb = error.__traceback__
        while tb.tb_next:
            tb = tb.tb_next
        print('Incomplete:', type(error).__name__, Path(tb.tb_frame.f_code.co_filename).name, tb.tb_lineno)
        raise
    Path('compression.json').write_text(json.dumps(result, indent=2))
    with Path('report.md').open('w') as out:
        render(result, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('report.md').read_text(), file=out)
