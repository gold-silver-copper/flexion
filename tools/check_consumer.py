"""Run the public English quickstart outside the workspace in GitHub Actions."""
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def check(app):
    text = (ROOT / 'docs/training.md').read_text()
    section = text.split('## 1. Use a generated crate\n')[1].split('\n## ', 1)[0]
    manifest, = re.findall(r'^```toml\n(.*?)^```$', section, re.M | re.S)
    source, = re.findall(r'^```rust\n(.*?)^```$', section, re.M | re.S)
    header = '[package]\nname = "consumer"\nversion = "0.0.0"\nedition = "2024"\n\n'
    (app / 'Cargo.toml').write_text(header + manifest.replace('/absolute/path/to/flexion', str(ROOT)))
    (app / 'src').mkdir()
    (app / 'src/main.rs').write_text(source)
    # Reuse versions fetched by the locked workspace check. Only the temporary
    # copy changes when Cargo prunes unused packages and adds the new root.
    shutil.copyfile(ROOT / 'Cargo.lock', app / 'Cargo.lock')
    graph = json.loads(subprocess.check_output(
        ['cargo', 'metadata', '--offline', '--format-version', '1'], cwd=app))
    if Path(graph['workspace_root']) != app or len(graph['workspace_members']) != 1:
        raise RuntimeError('expected a standalone consumer')
    packages = {p['name']: p for p in graph['packages']}
    if Path(packages['english']['manifest_path']) != ROOT / 'languages/english/Cargo.toml':
        raise RuntimeError('expected the generated English crate from this checkout')
    unwanted = packages.keys() & {'flexion-train', 'flexion-learn', 'flexion-configs', 'xtask'}
    if unwanted:
        raise RuntimeError(f'training dependencies reached the consumer: {sorted(unwanted)}')
    subprocess.run(['cargo', 'run', '--frozen'], cwd=app, check=True)


if __name__ == '__main__':
    if os.environ.get('RUNNER_ENVIRONMENT') != 'github-hosted':
        raise SystemExit('GitHub-hosted runner required')
    with tempfile.TemporaryDirectory(dir=os.environ['RUNNER_TEMP']) as directory:
        check(Path(directory).resolve())
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as summary:
        print('English quickstart: standalone offline consumer passed (forward, given, reverse).', file=summary)
