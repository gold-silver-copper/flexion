"""Read pinned verb lexicons in memory. No source rows leave the runner."""
import csv
import gzip
import hashlib
import io
import json
import subprocess
import unicodedata
import zipfile
from collections import defaultdict
from pathlib import Path

PINS = json.loads(Path(__file__).with_name('datasets.json').read_text())
SLOTS = [(p, n) for n in ('sg', 'pl') for p in (1, 2, 3)]
CELLS = ['V;NFIN'] + [f'V;IND;PRS;{p};{n.upper()}' for p, n in SLOTS]


def fetch(pin):
    body = subprocess.check_output([
        'curl', '--fail', '--silent', '--show-error', '--location', '--proto', '=https',
        '--max-time', '180', '--retry', '3', pin['url']])
    if hashlib.sha256(body).hexdigest() != pin['sha256']:
        raise ValueError('lexicon checksum mismatch')
    return body


def normalized(text, language, phon):
    text = text.strip()
    if phon:
        # Paralex uses whitespace to delimit sound segments, not orthographic words.
        text = ''.join(text.split())
    else:
        text = text.lower()
        if language == 'latin':
            text = unicodedata.normalize('NFD', text).replace('\u0304', '').replace('\u0306', '')
            text = text.replace('j', 'i').replace('v', 'u')
    text = unicodedata.normalize('NFC', text)
    if not 1 <= len(text) <= 64 or not any(c.isalpha() for c in text):
        return None
    if any(c.isspace() or c in '#<>;|,/()[]' or not c.isprintable() for c in text):
        return None
    if not phon and not text.isalpha():
        return None
    return text


def paralex(raw, language, phon):
    if language == 'french':
        with zipfile.ZipFile(io.BytesIO(raw)) as archive:
            raw = archive.read('vlexique-main/vlexique_paradigms.csv')
        tags = ['inf'] + [f'ind.prs.{p}.{n}' for p, n in SLOTS]
    else:
        tags = ['prs.act.inf'] + [f'prs.act.ind.{p}.{n}' for p, n in SLOTS]
    lookup = {tag: i for i, tag in enumerate(tags)}
    for row in csv.DictReader(io.TextIOWrapper(io.BytesIO(raw), encoding='utf-8-sig')):
        if row['cell'] in lookup:
            yield row['lexeme'], lookup[row['cell']], row['phon_form' if phon else 'orth_form']


def polimorf(raw):
    persons = {1: 'pri', 2: 'sec', 3: 'ter'}
    lookup = {f'fin:{n}:{persons[p]}:imperf': i for i, (p, n) in enumerate(SLOTS, 1)}
    seen = set()
    with gzip.open(io.BytesIO(raw), 'rt', encoding='utf-8') as stream:
        for line in stream:
            fields = line.rstrip('\r\n').split('\t')
            if len(fields) < 3 or fields[2] not in lookup:
                continue
            form, lexeme, tag = fields[:3]
            if lexeme not in seen:
                seen.add(lexeme)
                yield lexeme, 0, lexeme.partition(':')[0]
            yield lexeme, lookup[tag], form


def unimorph(raw, language):
    prefixes = {'latin': 'V;IND;ACT;PRS', 'french': 'V;IND;PRS', 'polish': 'V;PRS'}
    lookup = {f'{prefixes[language]};{p};{n.upper()}': i for i, (p, n) in enumerate(SLOTS, 1)}
    lookup['V;NFIN;ACT;PRS' if language == 'latin' else 'V;NFIN'] = 0
    for line in io.TextIOWrapper(io.BytesIO(raw), encoding='utf-8-sig'):
        fields = line.rstrip('\r\n').split('\t')
        if len(fields) == 3 and fields[2] in lookup:
            yield fields[0], lookup[fields[2]], fields[1]


def tables(rows, language, phon=False):
    entries = defaultdict(lambda: [set() for _ in CELLS])
    invalid = matched = 0
    for lexeme, slot, raw in rows:
        matched += 1
        text = normalized(raw, language, phon)
        if text is None:
            invalid += 1
        else:
            entries[lexeme][slot].add(text)
    result, conflicts, ids = {}, set(), {}
    for lexeme, cells in entries.items():
        if len(cells[0]) != 1 or not all(cells):
            continue
        paradigm = [sorted(forms) for forms in cells]
        lemma = paradigm[0][0]
        ids[lexeme] = lemma
        if lemma in result and result[lemma] != paradigm:
            conflicts.add(lemma)
        result[lemma] = paradigm
    for lemma in conflicts:
        del result[lemma]
    audit = dict(matched=matched, rejected_forms=invalid, complete_lexemes=len(ids),
                 incomplete=len(entries) - len(ids), ambiguous=len(conflicts), retained=len(result))
    return result, audit, {k: v for k, v in ids.items() if v in result}


def load(language):
    sources, audit, links = {}, {}, []
    for name, pin in PINS[language].items():
        raw = fetch(pin)
        if name == 'UniMorph':
            rows = unimorph(raw, language)
        elif name == 'PoliMorf':
            rows = polimorf(raw)
        else:
            rows = paralex(raw, language, False)
        sources[name], audit[name], ids = tables(rows, language)
        if name == 'Vlexique':
            phon = 'Vlexique-phon'
            sources[phon], audit[phon], sound_ids = tables(paralex(raw, language, True), language, True)
            links = [(ids[k], sound_ids[k]) for k in ids.keys() & sound_ids.keys()]
    return sources, audit, links
