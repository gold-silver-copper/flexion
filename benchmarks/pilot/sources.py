"""Hosted audit of the verb table schemas, not a scored experiment."""
import csv
import gzip
import hashlib
import io
import json
import os
import subprocess
import zipfile
from collections import Counter
from pathlib import Path

if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
    raise SystemExit('GitHub-hosted runner required')

report = {}

def get(url):
    data = subprocess.check_output(['curl','-fsSL','--proto','=https','--max-time','100',url])
    report[url] = hashlib.sha256(data).hexdigest()
    return data

pol = get('https://clarin-pl.eu/dspace/bitstream/handle/11321/577/polimorf-20180722.tab.gz?sequence=1')
tags = Counter()
with gzip.open(io.BytesIO(pol),'rt',encoding='utf8') as stream:
    for line in stream:
        cols=line.strip().split('\t')
        if len(cols)>=3 and cols[2].startswith('fin:'):
            tags[cols[2]]+=1
print('PoliMorf',tags.most_common(15), flush=True)
uni=get('https://raw.githubusercontent.com/unimorph/pol/021f30fde6529be8433ec2f0e41b062f1c694c4c/pol')
print('UniMorph',Counter(t[2] for t in (v.split('\t') for v in uni.decode().splitlines()) if len(t)==3 and t[2].startswith(('V;PRS','V;FUT'))).most_common(20),flush=True)
meta=json.loads(get('https://zenodo.org/api/records/22769916'))
print(meta['metadata']['title'],meta['metadata'].get('license'),[(f['key'],f['size']) for f in meta['files']], flush=True)
url='https://zenodo.org/records/22769916/files/vlexique-main-v2.1.1.zip'
raw=get(url)
print('digests',report,flush=True)
with zipfile.ZipFile(io.BytesIO(raw)) as z:
    print('Tables', [n for n in z.namelist() if n.endswith(('.csv','.md'))][:30],flush=True)
    for name in z.namelist():
        if name.endswith(('paradigms.csv','lexemes.csv')):
            with z.open(name) as f:
                reader=csv.DictReader(io.TextIOWrapper(f,encoding='utf-8-sig'))
                print(name,reader.fieldnames,flush=True)
                if 'cell' in reader.fieldnames:
                    print(Counter(r['cell'] for r in reader).most_common(12), flush=True)
        if name.lower().endswith('readme.md'):
            print([s[:400] for s in z.read(name).decode().splitlines() if 'flexique' in s.lower()][:6],flush=True)
Path('sources.json').write_text(json.dumps(report,indent=2))
