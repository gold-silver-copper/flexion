"""Fail closed if the incoming scorer trees differ from the development freeze."""
import os
import subprocess


FROZEN = {
    'benchmarks/compatibility': '279638f9ce8dedb6dfe5434ce77670e0a899dd5b',
    'benchmarks/pilot': 'e99c5bcaf21cc17bddc4d5b76e80eec4ff7303ff',
    'crates/flexion-learn': 'd5b61e613c035b358675488e7daef2b86e99ace0',
    'crates/flexion': '7fde939071d8f2ce5f93dee5742fe9606c52bdb5',
    'xtask/examples/evidence_census.rs': '2d1227689a87cb0cb60d55e79f728985ce366b03',
}

if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    for path, expected in FROZEN.items():
        actual = subprocess.check_output(['git', 'rev-parse', f'HEAD:{path}'], text=True).strip()
        if actual != expected:
            raise SystemExit(f'{path}: changed since 289cc8da')
    print('Development mechanisms and controls match 289cc8da.')
