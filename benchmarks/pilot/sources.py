"""One-time CI source audit; never emit lexemes or realizations."""
import csv
import hashlib
import io
import json
import os
import re
import subprocess
from pathlib import Path

if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
    raise SystemExit('GitHub-hosted runner required')

latin = 'https://raw.githubusercontent.com/matteo-pellegrini/LatInfLexi/60c6f115a354abc3ad24456a5bbba7f3b7cae8fc/LatInfLexi-'
sources = {
    'latin-cells': latin + 'cells.csv',
    'latin-forms': latin + 'forms.csv',
    'polish': 'https://download.sgjp.pl/morfeusz/20221204/polimorf-20221204.tab.gz',
    'index': 'https://download.sgjp.pl/morfeusz/20221204/',
    'paralex': 'https://www.paralex-standard.org/datasets/',
    'zenodo': 'https://zenodo.org/api/records?q=title%3Aflexique&size=10',
    'datacite': 'https://api.datacite.org/dois?query=titles.title%3Aflexique',
}
report = {}
for name, url in sources.items():
    data = subprocess.run(['curl', '-fsSL', '--max-time', '80', '--proto', '=https', url], capture_output=True)
    entry = report[name] = dict(url=url, status=data.returncode)
    if data.returncode:
        entry['error'] = data.stderr.decode()[:200]
    else:
        raw = data.stdout
        entry.update(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())
        if name == 'latin-cells':
            entry['cells'] = [r['cell_id'] for r in csv.DictReader(io.StringIO(raw.decode('utf8')))][:48]
        if name == 'latin-forms':
            entry['header'] = raw.partition(b'\n')[0].decode()
        if name == 'polish' and raw.startswith(b'\x1f\x8b'):
            import gzip
            with gzip.GzipFile(fileobj=io.BytesIO(raw)) as stream:
                entry['license'] = []
                for _ in range(30):
                    line = stream.readline().decode('utf8', errors='replace').strip()
                    if '\t' in line:
                        break
                    entry['license'].append(line[:240])
        if name in ('index', 'paralex'):
            entry['links'] = [v for v in re.findall('href="([^"]+)"', raw.decode()) if re.search('polimorf|flexique|lexic|dataset', v, re.I)][:30]
        if name == 'datacite':
            entry['datasets'] = [(r['id'], r['attributes']['titles'][0]['title'], r['attributes']['url']) for r in json.loads(raw)['data']]
        if name == 'zenodo':
            entry['datasets'] = [(r['id'],r['metadata']['title'],[f['key'] for f in r.get('files',[])]) for r in json.loads(raw)['hits']['hits']]
    print(name,entry,flush=True)
Path('sources.json').write_text(json.dumps(report,indent=2))
