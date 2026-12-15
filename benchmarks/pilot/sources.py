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
    'polish': 'https://clarin-pl.eu/dspace/bitstream/handle/11321/577/polimorf-20180722.tab.gz?sequence=1',
    'index': 'https://download.sgjp.pl/morfeusz/',
    'llf': 'https://www.llf.cnrs.fr/datasheets/flexique',
    'article': 'https://www.peren-revues.fr/lexique/1129',
    'gl': 'https://gitlab.com/api/v4/projects?search=flexique',
    'fr': 'https://api.nakala.fr/search?q=flexique',
    'nakala': 'https://api.nakala.fr/search?q=Flexique',
    'uni-lat':'https://raw.githubusercontent.com/unimorph/lat/050924c9f013e6aba4d7c87be243a1d79b6c5b10/lat',
    'uni-fra':'https://raw.githubusercontent.com/unimorph/fra/f672f8cceb2d5f5a1e2241b5622c8845f8274635/fra',
    'uni-pol':'https://raw.githubusercontent.com/unimorph/pol/021f30fde6529be8433ec2f0e41b062f1c694c4c/pol',
    'paralex': 'https://www.paralex-standard.org/datasets/',
    'zenodo': 'https://zenodo.org/api/records?q=flexique&size=10',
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
        if name in ('index', 'paralex','llf','article'):
            entry['links'] = [v for v in re.findall('href="([^"]+)"', raw.decode(errors='replace')) if re.search('polimorf|flexique|zenodo|nakala|gitlab|gitHub|latest|current|2026|\.zip|lexique[.]org', v, re.I)][:45]
        if name.startswith('uni-'):
            from collections import Counter
            tags=Counter(t[2] for t in (v.split('\t') for v in raw.decode().splitlines()) if len(t)==3 and t[2].startswith('V;') and re.fullmatch('[A-Z0-9;]+',t[2]))
            entry['tags']=tags.most_common(28)
        if name=='gl':entry['projects']=[r['web_url'] for r in json.loads(raw)]
        if name in ('fr','nakala'):entry['ids']=re.findall('10.34847/[^\" ]+',raw.decode())[:8]
        if name == 'datacite':
            entry['datasets'] = [(r['id'], r['attributes']['titles'][0]['title'], r['attributes']['url']) for r in json.loads(raw)['data']]
        if name == 'zenodo':
            entry['datasets'] = [(r['id'],r['metadata']['title'],[f['key'] for f in r.get('files',[])]) for r in json.loads(raw)['hits']['hits']]
    print(name,entry,flush=True)
Path('sources.json').write_text(json.dumps(report,indent=2))
