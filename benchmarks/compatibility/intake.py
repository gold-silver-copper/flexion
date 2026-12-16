"""Read only the four named public lexicons, never repositories or task splits."""
import hashlib
import json
import os
import subprocess
from collections import Counter
from pathlib import Path

# UniMorph contributors, CC BY-SA 3.0, https://creativecommons.org/licenses/by-sa/3.0/
# por, est, nld credit Wikipedia; ara credits English Wiktionary for the plain file.
# Do not use ara_atb, ara_new, treebanks, glosses or any auxiliary data.
PINS = {
    'por': ('fc2778e08e2da476d9d2f27f15f218b1cbb25ad5', '890acf7511f66b1d34032590e7016a547a7baa48'),
    'ara': ('e9b7521ab75e3a7da6f996a428031164993e6f19', '635cf7c6d400ae08af02eeac3175371072cb3ada'),
    'est': ('97663990872e6bbc06701839d33462833676ebc2', '8983d8b4faa61f437f8e0549a44fd0c25e4bdd25'),
    'nld': ('7654cbfbb81589d03f98231cec2e3ad21ee9e8aa', '729dde957435e8ef55840d4c8400c94bfb0f5a95'),
}


def fetch(language):
    revision, blob = PINS[language]
    url = f'https://raw.githubusercontent.com/unimorph/{language}/{revision}/{language}'
    body = subprocess.check_output(['curl', '--fail', '--silent', '--proto', '=https', '--retry', '2',
                                    '--max-time', '150', url], stderr=subprocess.DEVNULL)
    if hashlib.sha1(f'blob {len(body)}\0'.encode() + body).hexdigest() != blob:
        raise ValueError(f'{language}: mismatched pinned Git object')
    return body


def rows(body):
    for line in body.decode('utf-8-sig').splitlines():
        fields = line.split('\t')
        if len(fields) == 3:
            yield fields[0], fields[1], frozenset(fields[2].split(';'))


def conventions(body):
    # Fixed descriptive categories only; no strings from a source enter output.
    counts = Counter()
    people = {'1', '2', '3'}
    numbers = {'SG', 'PL'}
    for _, _, tags in rows(body):
        if 'V' not in tags or len(tags & people) != 1 or len(tags & numbers) != 1:
            continue
        counts['person-number'] += 1
        rest = tags - people - numbers - {'V'}
        if not rest & {'PRS', 'IPFV', 'IMPF'}:
            continue
        if rest - {'PRS', 'IPFV', 'IMPF', 'IND', 'ACT', 'MASC', 'M'}:
            counts['other-features'] += 1
            continue
        tense = 'present' if 'PRS' in rest else 'imperfective'
        mood = 'indicative' if 'IND' in rest else 'unmarked'
        voice = 'active' if 'ACT' in rest else 'unmarked'
        gender = 'masculine' if rest & {'MASC', 'M'} else 'common'
        counts['/'.join((tense, mood, voice, gender))] += 1
    return counts


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    report = {}
    for language, (revision, blob) in PINS.items():
        body = fetch(language)
        report[language] = dict(revision=revision, blob=blob, sha256=hashlib.sha256(body).hexdigest(),
                                terms=f'https://github.com/unimorph/{language}/blob/{revision}/README.md',
                                conventions=conventions(body))
    sha = os.environ['GITHUB_SHA']
    Path('intake.json').write_text(json.dumps(dict(sha=sha, sources=report), indent=2))
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as out:
        print(f'## UniMorph intake · {sha}\n\nCC BY-SA 3.0 · metadata only; no model fits or outcomes.\n', file=out)
        for language, row in report.items():
            print(f"- [{language}]({row['terms']}): {dict(row['conventions'])}", file=out)
