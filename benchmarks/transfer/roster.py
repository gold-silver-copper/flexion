"""Eligibility only. Never save evaluation rosters or draw a replacement sample."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import sys
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'compatibility'))
sys.path.insert(0, str(ROOT / 'pilot'))
import intake
import pilot
import polish
import roster_reference
from sources import PINS, SLOTS, load

DIGESTS = {
    'por': 'af71c94afbb857b3875817d8edb8ea4a1211d902326b74de4d86de85ea348944',
    'ara': '01663d08dbc6bb2a4207749cb4c000926c72c7cf9ec3faa8521e4cb5e9d690f1',
    'est': '602b778567b4607514ee380152fe8a6ccd70dbc15190339f7f5a6d9a710b899f',
    'nld': '86f3504cc426c9beffe8566406294f7f71505d46a2bba8773bdcf2e9c5a3d750',
}
OLD = {'french': 'Vlexique', 'polish': 'PoliMorf'}


def word(raw):
    text = unicodedata.normalize('NFC', raw.strip().lower())
    if not 1 <= len(text) <= 64 or not text[0].isalpha():
        return None
    if all(c.isalpha() or unicodedata.category(c).startswith('M') for c in text):
        return text
    return None


def slot(language, tags):
    for i, (person, number) in enumerate(SLOTS, 1):
        base = {'V', 'IND', str(person), number.upper()}
        if not base <= tags:
            continue
        if language == 'ara':
            gender = [set()] if person == 1 else [{'MASC'}, {'M'}]
            if any(tags == base | {'ACT', aspect} | g for aspect in ('IPFV', 'IMPF') for g in gender):
                return i
        elif language == 'est':
            if tags - {'ACT', 'PERS', 'POS'} == base | {'PRS'}:
                return i
        elif tags == base | {'PRS'}:
            return i
    return None


def extract(language, rows):
    entries = defaultdict(lambda: [set() for _ in range(7)])
    encodings = defaultdict(set)
    for lemma, form, tags in rows:
        target = slot(language, tags)
        if target is None:
            continue
        encodings[target].add(tags)
        x, y = word(lemma), word(form)
        if x and y:
            entries[lemma][0].add(x)
            entries[lemma][target].add(y)
    result, conflicts = {}, set()
    for cells in entries.values():
        if not all(cells):
            continue
        table = [sorted(forms) for forms in cells]
        x = table[0][0]
        if x in result and result[x] != table:
            conflicts.add(x)
        result[x] = table
    for x in conflicts:
        del result[x]
    valid = len(encodings) == 6 and all(len(v) == 1 for v in encodings.values())
    if language == 'ara':
        aspects = {tag for slot_tags in encodings.values() for tags in slot_tags
                   for tag in tags & {'IPFV', 'IMPF'}}
        valid = valid and len(aspects) == 1
    return (result if valid else {}), dict(unambiguous_slots=valid, complete=len(result), conflicts=len(conflicts))


def order(domain, item):
    return hashlib.sha256(f'flexion-compatibility-v1:{domain}:{item}'.encode()).digest()


def choose(roots, excluded):
    reps = {}
    for x in sorted(roots, key=lambda x: order('lemma', x)):
        root = roots[x]
        if root not in excluded:
            reps.setdefault(root, x)
    ranked = sorted(reps, key=lambda root: order('family', root[1]))
    return [reps[key] for key in ranked[:80]], len(reps)


def exposure(language, sources, links, groups):
    teach, _, _ = pilot.split(sources, links)
    excluded = {groups[n][x] for n in sources for x in sources[n].keys() - set(teach[n])}
    for name, pool in pilot.pools(sources, teach, OLD[language]):
        for x, _ in pool:
            if name == 'combined':
                name_for_key = OLD[language] if x in sources[OLD[language]] else 'UniMorph'
            else:
                name_for_key = name
            excluded.add(groups[name_for_key][x])
    if language == 'polish':
        for arm in polish.arms(sources, teach, pilot.N)[1:3]:
            excluded.update(groups['UniMorph'][x] for x, _ in arm)
    return teach[OLD[language]][:pilot.N], excluded


def select(language, sources, links):
    groups = pilot.families(sources, links)
    fits, counts = {}, {}
    if language in OLD:
        teaching, excluded = exposure(language, sources, links, groups)
        for name in (OLD[language], 'UniMorph'):
            held, counts[name] = choose(groups[name], excluded)
            if len(held) == 80:
                fits[name] = teaching, held
    else:
        roots = groups[language]
        held, counts[language] = choose(roots, set())
        if counts[language] >= 380:
            blocked = {roots[x] for x in held}
            eligible = [x for x in roots if roots[x] not in blocked]
            fits[language] = sorted(eligible, key=lambda x: order('lemma', x))[:pilot.N], held
    roster_reference.check(language, sources, links, fits)
    for name, (keys, roster) in fits.items():
        primary = OLD.get(language, language)
        seen = {groups[primary][x] for x in keys}
        held = {groups[name][x] for x in roster}
        if seen & held or len(held) != 80 or len(set(keys)) != pilot.N:
            raise ValueError('overlap or insufficient families')
    return groups, fits, counts


def prepare(language):
    if language in OLD:
        sources, _, links = load(language)
        audit = dict(pins=PINS[language])
    else:
        body = intake.fetch(language)
        if hashlib.sha256(body).hexdigest() != DIGESTS[language]:
            raise ValueError('intake checksum drift')
        table, audit = extract(language, intake.rows(body))
        sources, links = {language: table}, []
        audit.update(revision=intake.PINS[language][0], sha256=DIGESTS[language])
    groups, fits, counts = select(language, sources, links)
    audit.update(available_components=counts, eligible=sorted(fits))
    return sources, groups, fits, audit


def primary_pair(report):
    if 'por' in report['por']['eligible']:
        for other in ('ara', 'est'):
            if other in report[other]['eligible']:
                return ['por', other]
    return []


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    report = {}
    for language in (*DIGESTS, *OLD):
        print('Checking', language, flush=True)
        try:
            report[language] = prepare(language)[3]
        except Exception as error:
            print('Eligibility halted:', language, type(error).__name__, flush=True)
            raise
    pair = primary_pair(report)
    result = dict(sha=os.environ['GITHUB_SHA'], sources=report, primary=pair)
    Path('eligibility.json').write_text(json.dumps(result, indent=2))
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print('## Eligibility only · independent roster agreement · no model outcomes\n', file=out)
        print('Primary pair:', pair or 'none; gate closed', file=out)
        for language, row in report.items():
            print(f"- {language}: {row['available_components']} available; eligible: {row['eligible']}", file=out)
