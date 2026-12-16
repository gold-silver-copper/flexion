"""Materialize a disposable outside Rust caller on a hosted runner, not in the library."""
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / 'target/lab-consumer'


def history():
    # Do not mix reproduction percentages with held-out top-1.
    lines = (ROOT / 'README.md').read_text().split('| language | part of speech | held-out words |', 1)[1]
    for line in lines.splitlines()[2:]:
        if not line.startswith('|'):
            break
        cols = [s.strip() for s in line.split('|')[1:-1]]
        label = '/'.join(cols[:2])
        row = dict(words=int(cols[2]), forms=int(cols[3]), published=cols[4])
        top = re.match(r'\*\*([0-9.]+)%\*\*', cols[4])
        if top and cols[6].endswith('%') and row['forms']:
            reach = float(cols[6][:-1])
            accuracy = float(top[1])
            row.update(top=accuracy, reach=reach, misranked_pp=round(reach-accuracy, 2),
                       missing_pp=round(100-reach, 2), whole_word=cols[7],
                       full_spelling=cols[10], principal_parts=cols[11], clue_curve=cols[12])
        yield label, row


def typed_call(module, lang, part, x, z):
    # Exercise an actual generated cell constructor, not merely its integer ID.
    text = module.read_text()
    body = text.split('pub enum Cell {', 1)[1].split('}', 1)[0]
    body = re.sub(r'//[^\n]*', '', body)
    variant = re.match(r'\s*(\w+)\s*(?:\(([^)]*)\))?\s*,', body)
    if not variant:
        raise ValueError(f'unrecognized generated Cell: {part}')
    cell = 'Cell::' + variant[1]
    if variant[2]:
        args = [a.strip().replace('crate::', lang + '::') + '::ALL[0]'
                for a in variant[2].split(',') if a.strip()]
        cell += '(' + ', '.join(args) + ')'
    ty = re.search(r"pub struct (\w+)<'w>", text)[1]
    return f'''{{
        use {lang}::{part}::{{GRAMMAR, Cell, {ty}}};
        let x = {json.dumps(x, ensure_ascii=False)};
        let clue = {json.dumps(z, ensure_ascii=False)};
        let cell = {cell};
        assert_eq!(cell.index(), 0);
        let g: &dyn flexion::Analyze = &GRAMMAR;
        let typed = {ty}::new(x);
        let items = typed.candidates(cell);
        assert!(items == g.candidates(x, 0, &flexion::Known::default()));
        assert!(typed.form(cell) == items.first().map_or(x, |c| c.form.as_str()));
        let known = flexion::Known {{ forms: &[(0, clue)], ..Default::default() }};
        assert!(typed.given(cell, clue).candidates(cell) == g.candidates(x, 0, &known));
        let mut row = probe::probe(g, x, clue);
        row["paradigms"] = serde_json::json!(GRAMMAR.paradigms.len());
        row["relations"] = serde_json::json!(GRAMMAR.relations.len());
        row["slots"] = serde_json::json!(GRAMMAR.slots.len());
        row
    }}'''


def generate():
    with (HERE / 'languages.tsv').open() as f:
        matrix = list(csv.DictReader(f, delimiter='\t'))
    languages = ROOT / 'languages'
    actual = {p.name for p in languages.iterdir() if (p / 'Cargo.toml').exists()}
    if len(matrix) != len(actual) or actual != {r['language'] for r in matrix}:
        raise ValueError('language inventory drift')
    manifest = ['[workspace]', '[package]', 'name="lab-consumer"', 'version="0.0.0"',
                'edition="2024"', 'publish=false', '[dependencies]', 'serde_json="1"',
                'unicode-normalization="0.1"', 'flexion={path="../../crates/flexion",features=["research"]}']
    src = ['mod probe;', 'fn main() {']
    metadata = {}
    old = dict(history())
    for spec in matrix:
        lang = spec['language']
        manifest.append(f'{lang}={{path="../../languages/{lang}"}}')
        base = languages / lang / 'src'
        modules = set(re.findall(r'^pub mod (\w+);', (base / 'lib.rs').read_text(), re.M))
        parts = spec['parts'].split()
        if set(parts) != modules or len(parts) != len(modules):
            raise ValueError(f'{lang}: part inventory drift')
        for part in parts:
            folder = base / part
            key = lang + '/' + part
            x = spec['verb' if part == 'verb' else 'probe']
            call = typed_call(folder / 'mod.rs', lang.replace('-', '_'), part, x, spec['clue'])
            src.append(f'let row = {call};')
            src.append(f'println!("{{}}", serde_json::json!(["{key}", row]));')
            metadata[key] = dict(pressure=spec['pressure'], historical=old.get(key),
                                 module_source_bytes=sum(p.stat().st_size for p in folder.rglob('*.rs')))
    src.append('}')
    (OUT / 'src').mkdir(parents=True, exist_ok=True)
    shutil.copyfile(ROOT / 'Cargo.lock', OUT / 'Cargo.lock')
    shutil.copyfile(HERE / 'probe.rs', OUT / 'src/probe.rs')
    (OUT / 'Cargo.toml').write_text('\n'.join(manifest))
    (OUT / 'src/main.rs').write_text('\n'.join(src))
    return metadata


def run():
    metadata = generate()
    subprocess.run(['cargo', 'build', '--offline', '--release'], cwd=OUT, check=True)
    process = subprocess.run([OUT / 'target/release/lab-consumer'], stdout=subprocess.PIPE,
                             stderr=subprocess.DEVNULL, cwd=OUT)
    done = set()
    for line in process.stdout.splitlines():
        key, result = json.loads(line)
        if key in done or key not in metadata:
            raise ValueError('unexpected probe row')
        metadata[key]['synthetic'] = result
        done.add(key)
    if process.returncode or done != metadata.keys():
        raise ValueError(f'probe failed after {len(done)} rows; next: {next((k for k in metadata if k not in done), None)}')
    return metadata


def render(rows, out):
    print(f'## Flexion Lab · {len(rows)} shipped language/POS contracts', file=out)
    print('Historical percentages ≠ synthetic contract checks. Empty historical scores are not zero.', file=out)
    print('Work: derivation builds on the invented bare query. Reverse ambiguity is bounded (limit 8 + listed).\n', file=out)
    print('| Language/POS | Historical top | Reach | Headroom pp | Entire word | Cells | Gaps | Variants | Reverse readings | Repeated / batch top builds |', file=out)
    print('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|', file=out)
    for name, row in rows.items():
        hist = row['historical'] or {}
        old = [hist.get(k, '—') for k in ('top', 'reach', 'misranked_pp', 'whole_word')]
        bare = row['synthetic']['cases'][0]
        builds = bare['builds']
        items = [name, *old, bare['cells'], bare['gaps'], bare['variants'], row['synthetic']['reverse']['readings'],
                 f"{builds['repeated']} / {builds['top']}"]
        print('| ' + ' | '.join(map(str, items)) + ' |', file=out)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    rows = run()
    Path('matrix.json').write_text(json.dumps(dict(sha=os.environ['GITHUB_SHA'], rows=rows), indent=2))
    with Path('matrix.md').open('w') as out:
        render(rows, out)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(Path('matrix.md').read_text(), file=out)
