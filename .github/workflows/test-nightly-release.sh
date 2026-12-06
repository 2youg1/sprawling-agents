#!/bin/sh
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors
#
# Drives nightly-release.yml's prepare step with a mocked GitHub API.
# No network, tag, release, issue or repository write is possible here.

set -eu

root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT INT TERM
mkdir -p "$root/bin"
source_sha=${SPRAWLING_CI_SOURCE_SHA:-$(git rev-parse HEAD)}
other=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa

python - "$root" <<'PY'
import pathlib, sys
workflow = pathlib.Path(".github/workflows/nightly-release.yml").read_text(encoding="utf-8")


def step(name, stop):
    anchor = f'      - name: {name}\n'
    block = workflow.split(anchor, 1)[1].split('        run: |\n', 1)[1]
    return block.split(stop, 1)[0] if stop else block


prepare = step('decide whether this exact snapshot advances the channel', '\n\n  archive:')
prepare = prepare.replace('${{ github.event.repository.fork }}', 'false')
pathlib.Path(sys.argv[1], 'prepare.sh').write_text(prepare, encoding='utf-8')
# The retention step is the last one in the file, so nothing bounds it.
retain = step('retain the newest nightlies', None)
pathlib.Path(sys.argv[1], 'retain.sh').write_text(retain, encoding='utf-8')
PY

# GitHub validates the complete reusable-workflow graph before job conditions
# can skip its publication jobs. The call needs their grants as a ceiling,
# while every job that can actually build or advise stays read-only.
python - "$root" <<'PY'
import os, pathlib, re, subprocess, sys, tempfile


def job(path, name):
    text = pathlib.Path(path).read_text(encoding='utf-8')
    match = re.search(
        rf'(?ms)^  {re.escape(name)}:\n(.*?)(?=^  [a-z][a-z0-9_-]*:\n|\Z)',
        text,
    )
    if match is None:
        raise AssertionError(f'{path} has no {name} job')
    return match.group(1)


def permissions(block):
    lines = block.splitlines()
    try:
        start = lines.index('    permissions:')
    except ValueError as error:
        raise AssertionError('job has no explicit permissions') from error
    grants = {}
    for line in lines[start + 1:]:
        if not line.startswith('      '):
            break
        key, value = line.strip().split(':', 1)
        grants[key] = value.strip()
    return grants


caller = permissions(job('.github/workflows/nightly-release.yml', 'archive'))
expected = {'contents': 'write', 'id-token': 'write', 'attestations': 'write', 'actions': 'read'}
if caller != expected:
    raise AssertionError(f'nightly call ceiling is {caller}, expected {expected}')
for name in ('verify', 'advisories', 'archive'):
    block = job('.github/workflows/release.yml', name)
    grants = permissions(block)
    if grants != {'contents': 'read'}:
        raise AssertionError(f'release {name} can inherit publication grants: {grants}')
release = '.github/workflows/release.yml'
reports_job = job(release, 'kasanagi-acceptance-reports')
assert permissions(reports_job) == {'contents': 'read'}
assert "github.event_name == 'workflow_dispatch'" in reports_job
assert 'inputs.kasanagi-reports-sha' in reports_job
assert 'name: kasanagi-acceptance-reports' in reports_job
assert 'name: kasanagi-evidence-manifest' in reports_job
acceptance_job = job(release, 'kasanagi-release-acceptance')
acceptance = permissions(acceptance_job)
if acceptance != {'contents': 'read', 'actions': 'read'}:
    raise AssertionError(f'Kasanagi acceptance can inherit publication grants: {acceptance}')
print('nightly reusable-call permissions passed')

standard_crates = job(release, 'crates')
kasanagi_crates = job(release, 'kasanagi-crates')
selector = r'.packages[] | select(.publish == null and .name != "kasanagi") | "\(.name) \(.version)"'
assert f"jq -r '{selector}'" in standard_crates, 'ordinary publication must exclude Kasanagi before checking the registry'
assert '    needs: channel\n' in standard_crates, 'ordinary publication must run independently of Kasanagi acceptance'
assert 'PACKAGES: ${{ steps.pending.outputs.packages }}' in standard_crates
assert 'cargo publish --locked --no-verify --allow-dirty "${selected[@]}"' in standard_crates
assert '    needs: [kasanagi-crate-plan, kasanagi-release-acceptance]\n' in kasanagi_crates
assert "    if: needs.kasanagi-release-acceptance.outputs.authorized == 'true'\n" in kasanagi_crates
assert "    if: github.repository == '2youg1/sprawling-agents' && github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v') && !inputs.channel && !inputs.build-only\n" in acceptance_job
assert 'cargo deny --locked --manifest-path Kasanagi/desktop/Cargo.toml --config deny.toml check advisories' in job(release, 'advisories')
assert '    needs: [verify, advisories, archive]\n' in job(release, 'publish')
assert '        publish,\n' in job(release, 'kasanagi-npm-platforms')
assert '    needs: [publish, kasanagi-desktop-candidate, kasanagi-release-acceptance]\n' in job(release, 'kasanagi-desktop-release')
assert 'cargo publish --locked --no-verify --registry crates-io -p kasanagi ' in kasanagi_crates
assert len(re.findall(r'(?m)^ +cargo publish ', pathlib.Path(release).read_text(encoding='utf-8'))) == 2
legacy = job(release, 'kasanagi-legacy-candidate')
assert '    runs-on: ubuntu-24.04\n' in legacy
assert 'name: kasanagi-legacy-migration' in legacy
migration = legacy.split('      - name: exercise the pinned old npm release and the read-only Project import\n', 1)[1]
migration = migration.split('        run: |\n', 1)[1].split('\n      - ', 1)[0]
runner = r'''
python() { :; }
cargo() {
    if [[ "$LEGACY_RESULT" == missing ]]; then
        printf 'running 0 tests\n'
    elif [[ "$CARGO_TERM_COLOR" == always && "$*" != *' -- --ignored --exact --color never' ]]; then
        printf 'test legacy::tests::legacy_reads_public_release ... \033[32mok\033[0m\n'
    else
        printf 'test legacy::tests::legacy_reads_public_release ... ok\n'
    fi
}
'''
pathlib.Path(sys.argv[1], 'migration.sh').write_text(runner + migration, encoding='utf-8', newline='\n')
platforms = job(release, 'kasanagi-npm-platforms')
dependencies = re.search(r'(?m)^    needs:\s*\[([^]]*)\]', platforms)
assert dependencies is not None, 'Kasanagi npm platforms must declare their dependencies'
assert 'kasanagi-legacy-candidate' in {name.strip() for name in dependencies[1].split(',')}
registry_install = job(release, 'kasanagi-npm-registry-install')
python_setup = re.search(
    r'(?m)^      - uses: actions/setup-python@[^\n]+\n        with:\n          python-version: "(\d+)\.(\d+)"$',
    registry_install,
)
assert python_setup is not None, 'Kasanagi registry install must set up Python before it runs package.py'
assert tuple(map(int, python_setup.groups())) >= (3, 11), 'package.py requires Python 3.11 for tomllib'
assert python_setup.end() < registry_install.index('        run: python Kasanagi/release/package.py test-npm ')
scope = legacy.split('      - name: determine whether legacy acceptance is required\n', 1)[1]
scope = scope.split('        run: |\n', 1)[1].split('\n      - ', 1)[0]
with tempfile.TemporaryDirectory() as temp:
    path = pathlib.Path(temp)
    for version, required in [('0.19.0', 'false'), ('0.19.1', 'true'), ('0.20.0', 'true')]:
        (path / 'Cargo.toml').write_text(f'[workspace.package]\nversion = "{version}"\n', encoding='utf-8')
        output = path / 'output'
        output.write_text('', encoding='utf-8')
        subprocess.run(['sh', '-c', scope], cwd=temp, env=dict(os.environ, GITHUB_OUTPUT=str(output)), check=True)
        assert output.read_text(encoding='utf-8') == f'required={required}\n'
print('ordinary and accepted Kasanagi crates publication are separate')
PY

# Run the fixture from the verification shell. On Windows, reuse the Git
# for Windows Bash that xtask selected.
(
  cd "$root"
  export RUNNER_TEMP="$root" CARGO_TERM_COLOR=always
  LEGACY_RESULT=passed "${BASH:-bash}" migration.sh
  status=0
  LEGACY_RESULT=missing "${BASH:-bash}" migration.sh || status=$?
  test "$status" -eq 1
  grep -Fxq 'running 0 tests' target/kasanagi-legacy/legacy-migration.txt
)

python - <<'PY'
import importlib.util, io, json, os, pathlib, subprocess, sys, tempfile, zipfile
from contextlib import chdir
from unittest.mock import patch

sys.dont_write_bytecode = True
script = pathlib.Path('Kasanagi/release/acceptance.py').resolve()
with tempfile.TemporaryDirectory() as temp:
    output = pathlib.Path(temp, 'output')
    baseline = dict(os.environ, GITHUB_OUTPUT=str(output),
                    GITHUB_REPOSITORY='2youg1/sprawling-agents', GITHUB_EVENT_NAME='push')
    for version, ref, event, repository, authorized in (
        ('0.19.0', 'refs/tags/v0.19.0-261203', 'push', '2youg1/sprawling-agents', True),
        ('0.20.0', 'refs/tags/v0.19.0-261203', 'push', '2youg1/sprawling-agents', False),
        ('0.19.0', 'refs/tags/v0.19.0', 'push', '2youg1/sprawling-agents', False),
        ('0.19.0', 'refs/tags/v0.19.1-261203', 'push', '2youg1/sprawling-agents', False),
        ('0.19.0', 'refs/tags/v0.19.0-261203-extra', 'push', '2youg1/sprawling-agents', False),
        ('0.19.0', 'refs/heads/v0.19.0-261203', 'push', '2youg1/sprawling-agents', False),
        ('0.19.0', 'refs/tags/v0.19.0-261203', 'workflow_dispatch', '2youg1/sprawling-agents', False),
        ('0.19.0', 'refs/tags/v0.19.0-261203', 'push', 'other/repository', False),
    ):
        pathlib.Path(temp, 'Cargo.toml').write_text(f'[workspace.package]\nversion = "{version}"\n', encoding='utf-8')
        output.write_text('', encoding='utf-8')
        env = dict(baseline, GITHUB_REF=ref, GITHUB_EVENT_NAME=event, GITHUB_REPOSITORY=repository)
        subprocess.run(['python', str(script)], cwd=temp, env=env, check=True, capture_output=True)
        result = output.read_text(encoding='utf-8')
        assert ('authorized=true\n' in result) == authorized, (version, ref, event, repository, result)
        assert 'accepted=true\n' not in result, result
    spec = importlib.util.spec_from_file_location('acceptance', script)
    acceptance = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(acceptance)
    source = 'a' * 40
    evidence = pathlib.Path(temp, 'evidence.json')
    evidence.write_text(json.dumps({'source': source, 'cases': {
        name: {'artifact': 1, 'report': name, 'sha256': 'a' * 64, 'result': 'pass'}
        for name in acceptance.REQUIRED
    }}), encoding='utf-8')
    metadata = lambda path: (
        {'expired': False, 'size_in_bytes': 1, 'workflow_run': {
            'head_sha': source, 'head_repository_id': 1, 'id': 1}}
        if path.startswith('artifacts/') else {'conclusion': 'success', 'event': 'push'}
    )
    output.write_text('', encoding='utf-8')
    with patch.dict(os.environ, dict(baseline, GITHUB_REF='refs/tags/v0.19.1-261203', GITHUB_REPOSITORY_ID='1')):
        with patch.object(acceptance, 'EVIDENCE', evidence), patch.object(acceptance, 'action_metadata', metadata), \
             patch.object(acceptance, 'archived_reports'), patch.object(acceptance.subprocess, 'run'), \
             patch.object(acceptance, 'changes_between', return_value=[]):
            acceptance.approve()
    assert output.read_text(encoding='utf-8') == 'accepted=true\nauthorized=true\n'

    def git(*args):
        return subprocess.check_output(['git', '-c', 'user.name=Release Test',
                                        '-c', 'user.email=release-test@example.invalid',
                                        '-c', 'commit.gpgsign=false', *args],
                                       cwd=temp, text=True).strip()

    def write(path, text):
        file = pathlib.Path(temp, path)
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding='utf-8')

    def workspace(version, dependency):
        write('Cargo.toml', f'''[workspace.package]
version = "{version}"
[workspace.dependencies]
some-crate = "{dependency}"
local-crate = {{ path = "Kasanagi", version = "={version}" }}
''')
        write('Cargo.lock', f'''version = 4
[[package]]
name = "kasanagi"
version = "{version}"
dependencies = ["some-crate"]
[[package]]
name = "some-crate"
version = "{dependency}"
source = "registry+https://github.com/rust-lang/crates.io-index"
''')

    view = 'Kasanagi/desktop/src/views.rs'
    policy = 'Kasanagi/src/project_store/duress.rs'
    workspace('0.19.1', '1.2.3')
    write(view, 'fn style() { padding(6); }\n')
    write(policy, 'fn enrolled() -> bool { true }\n')
    git('init', '-q')
    git('add', 'Cargo.toml', 'Cargo.lock', view, policy)
    git('commit', '-qm', 'Reviewed source')
    source = git('rev-parse', 'HEAD')
    git('remote', 'add', 'origin', '.')
    reports = pathlib.Path(temp, acceptance.REPORTS)
    reports.mkdir()
    (reports / 'source.txt').write_text(f'{source}\n', encoding='utf-8')

    def report(name, result='pass', reviewed_source=source, body='Synthetic report'):
        return f'Case: {name}\nSource: {reviewed_source}\nResult: {result}\n\n{body}\n'

    for name in acceptance.REQUIRED:
        (reports / f'{name}.md').write_text(report(name), encoding='utf-8')
    git('add', acceptance.REPORTS)
    git('commit', '-qm', 'Reports on a separate ref')
    reports_commit = git('rev-parse', 'HEAD')
    staged = pathlib.Path(temp, 'staged-reports')
    stage = ['python', str(script), 'stage-reports', reports_commit, str(staged)]
    mismatch = subprocess.run(stage, cwd=temp, capture_output=True, text=True, check=False)
    assert mismatch.returncode != 0 and 'reports name a different source' in mismatch.stderr
    git('checkout', '--detach', '--quiet', source)
    subprocess.run(stage, cwd=temp, check=True, capture_output=True)
    result = subprocess.check_output(['python', str(script), 'manifest', str(staged), '42'],
                                     cwd=temp, text=True)
    manifest = json.loads(result)
    assert manifest['source'] == source and manifest['source'] != reports_commit
    assert set(manifest['cases']) == acceptance.REQUIRED
    assert all(receipt['artifact'] == 42 for receipt in manifest['cases'].values())

    def report_zip():
        zipped = io.BytesIO()
        with zipfile.ZipFile(zipped, 'w') as archive:
            for report in staged.iterdir():
                archive.write(report, report.name)
        zipped.seek(0)
        return zipped

    receipts = list(manifest['cases'].items())
    with patch.object(acceptance, 'github', return_value=report_zip()):
        acceptance.archived_reports(42, source, receipts)

    def gate(decision=None, *, corrupt=False):
        evidence = dict(manifest)
        if decision is not None:
            evidence['reuse'] = decision
        write(acceptance.EVIDENCE, json.dumps(evidence))
        output.write_text('', encoding='utf-8')
        env = dict(baseline, GITHUB_REF='refs/tags/v0.19.2-261206', GITHUB_REPOSITORY_ID='1')
        with chdir(temp), patch.dict(os.environ, env), patch.object(acceptance, 'action_metadata', metadata), \
             patch.object(acceptance, 'github', side_effect=lambda _: io.BytesIO() if corrupt else report_zip()):
            acceptance.approve()
        return output.read_text(encoding='utf-8')

    authorized = 'accepted=true\nauthorized=true\n'
    workspace('0.19.2', '1.2.3')
    write('RefRain/src/appearance.css', 'body { color: navy; }\n')
    git('add', 'RefRain/src/appearance.css')
    git('commit', '-qam', 'Bump the workspace version and restyle RefRain')
    assert gate() == authorized
    workspace('0.19.2', '1.2.4')
    write(view, 'fn style() { padding(8); }\n')
    git('commit', '-qam', 'Refresh a dependency and visual spacing')
    decision = {'source': git('rev-parse', 'HEAD'), 'reason': 'Dependency and spacing preserve the reviewed behavior.'}
    assert gate() == ''
    assert gate(decision) == authorized
    try:
        gate(decision, corrupt=True)
    except zipfile.BadZipFile:
        assert output.read_text(encoding='utf-8') == ''
    else:
        raise AssertionError('A reuse decision must still verify the reviewed report bytes')

    workspace('0.19.3', '1.2.4')
    git('commit', '-qam', 'Bump the workspace version again')
    assert gate(decision) == authorized
    later_version = git('rev-parse', 'HEAD')
    cargo = pathlib.Path(temp, 'Cargo.toml').read_text(encoding='utf-8')
    write('Cargo.toml', cargo.replace('some-crate = "1.2.4"', 'some-crate = { version = "1.2.4", features = ["new"] }'))
    git('commit', '-qam', 'Change the feature set')
    assert gate(dict(decision, source=git('rev-parse', 'HEAD'))) == ''
    git('checkout', '--detach', '--quiet', later_version)
    lock = pathlib.Path(temp, 'Cargo.lock').read_text(encoding='utf-8')
    write('Cargo.lock', lock.replace(acceptance.CRATES_IO, 'git+https://example.invalid/some-crate'))
    git('commit', '-qam', 'Change the dependency source')
    assert gate(dict(decision, source=git('rev-parse', 'HEAD'))) == ''
    git('checkout', '--detach', '--quiet', later_version)
    write(view, 'fn style() { padding(10); }\n')
    git('commit', '-qam', 'Change the reviewed presentation again')
    assert gate(decision) == ''
    write(policy, 'fn enrolled() -> bool { false }\n')
    git('commit', '-qam', 'Change the protected file enrollment decision')
    assert gate(dict(decision, source=git('rev-parse', 'HEAD'))) == ''

    review = staged / 'security-review.md'
    review.write_text(report('security-review', body='Changed after review'), encoding='utf-8')
    with patch.object(acceptance, 'github', return_value=report_zip()):
        try:
            acceptance.archived_reports(42, source, receipts)
        except ValueError as error:
            assert 'security-review: security-review.md does not match' in str(error)
        else:
            raise AssertionError('The manifest must pin each reviewed report by digest')

    for invalid in (report('security-review', result='fail'),
                    report('security-review', reviewed_source=reports_commit)):
        review.write_text(invalid, encoding='utf-8')
        generation = subprocess.run(['python', str(script), 'manifest', str(staged), '42'],
                                    cwd=temp, capture_output=True, text=True, check=False)
        assert generation.returncode != 0 and 'must explicitly record a pass' in generation.stderr
        manifest['cases']['security-review']['sha256'] = acceptance.hashlib.sha256(invalid.encode()).hexdigest()
        with patch.object(acceptance, 'github', return_value=report_zip()):
            try:
                acceptance.archived_reports(42, source, receipts)
            except ValueError as error:
                assert 'security-review must explicitly record a pass' in str(error)
            else:
                raise AssertionError('A valid digest cannot authorize an unapproved report')
print('Kasanagi scoped authorization and acceptance report receipts passed')
PY

python - <<'PY'
import argparse, base64, hashlib, importlib.util, io, json, os, pathlib, sys, tarfile, tempfile, zipfile
from types import SimpleNamespace
from unittest.mock import patch

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('package', 'Kasanagi/release/package.py')
package = importlib.util.module_from_spec(spec)
spec.loader.exec_module(package)
with tempfile.TemporaryDirectory() as temp:
    archive = pathlib.Path(temp, 'root.tgz')
    payload = json.dumps({'name': package.NPM_NAME, 'version': '0.19.1'}).encode()
    with tarfile.open(archive, 'w:gz') as tar:
        entry = tarfile.TarInfo('package/package.json')
        entry.size = len(payload)
        tar.addfile(entry, io.BytesIO(payload))
    digest = base64.b64encode(hashlib.sha512(archive.read_bytes()).digest()).decode('ascii')
    args = argparse.Namespace(archives=[archive], stage=False)
    existing = {'dist': {'integrity': f'sha512-{digest}'}}
    with patch.dict(os.environ, {'GITHUB_REF_NAME': 'v0.19.1-261204'}), \
         patch.object(package, 'registry_version', side_effect=lambda _, version: (
             {'version': '0.19.2'} if version == 'latest' else existing)), \
         patch.object(package, 'run') as npm, patch.object(package.time, 'sleep'):
        package.publish_npm(args)
        npm.assert_not_called()
        existing['dist']['integrity'] = 'unexpected digest'
        try:
            package.publish_npm(args)
        except ValueError as error:
            assert 'has different bytes on npm' in str(error)
        else:
            raise AssertionError('A newer default does not excuse a mismatched candidate')
        npm.assert_not_called()
print('Kasanagi npm rerun preserves a newer latest and checks the existing tarball')

with tempfile.TemporaryDirectory() as temp:
    root = pathlib.Path(temp)
    for version in ('1.0.0', '1.0.1'):
        source = root / 'registry' / 'src' / 'fixture' / f'dependency-{version}'
        source.mkdir(parents=True)
        (source / 'Cargo.toml').write_text('[package]\nname = "dependency"\n', encoding='utf-8')
        (source / 'LICENSE').write_text(f'Fixture license for {version}\n', encoding='utf-8')
    binary = root / 'fixture.exe'
    binary.write_bytes(b'fixture')

    def cargo_tree(*command, **_):
        assert command[command.index('--target') + 1] == 'x86_64-pc-windows-msvc'
        manifest = pathlib.Path(command[command.index('--manifest-path') + 1])
        version = '1.0.1' if manifest.parent.name == 'desktop' else '1.0.0'
        return SimpleNamespace(stdout=f'dependency v{version}|MIT\n')

    with patch.dict(os.environ, {'CARGO_HOME': temp}), \
         patch.object(package, 'metadata', return_value={'version': '0.19.1'}), \
         patch.object(package, 'run', side_effect=cargo_tree):
        package.pack_desktop(argparse.Namespace(out=root, platform='win32-x64',
                                                 binary=binary, mcp_binary=binary))
    with zipfile.ZipFile(root / 'kasanagi-desktop-0.19.1-win32-x64.zip') as archive:
        assert {'Kasanagi.exe', 'kusanagi.exe'}.issubset(archive.namelist())
        notices = archive.read('THIRD-PARTY-NOTICES.txt').decode()
        assert 'dependency-1.0.0 · MIT' in notices and 'dependency-1.0.1 · MIT' in notices
print('Kasanagi desktop archive carries both target dependency versions')
PY

cat > "$root/bin/gh" <<'SH'
#!/bin/sh
set -eu
case "$1" in
    api)
        case "$2" in
            *'/releases?per_page=100') cat "$MOCK_RELEASES" ;;
            *'/actions/workflows/ci.yml/runs?'*) cat "$MOCK_CI" ;;
            *'/git/ref/tags/'*)
                test -n "${MOCK_TAG_REF:-}" || { printf 'not found\n' >&2; exit 1; }
                cat "$MOCK_TAG_REF"
                ;;
            *'/git/tags/'*)
                test -n "${MOCK_TAG_OBJECT:-}" || { printf 'not found\n' >&2; exit 1; }
                cat "$MOCK_TAG_OBJECT"
                ;;
            *'/compare/'*)
                test "${MOCK_STANDING:-}" != error || { printf 'not found\n' >&2; exit 1; }
                printf '{"status":"%s"}\n' "$MOCK_STANDING"
                ;;
            *) printf 'unexpected gh api call: %s\n' "$2" >&2; exit 92 ;;
        esac
        ;;
    release)
        test "$2" = delete || exit 93
        printf '%s\n' "$3" >> "$MOCK_DELETIONS"
        ;;
    *) exit 91 ;;
esac
SH
chmod +x "$root/bin/gh"

# Prepare's Git queries consume this fixture, not mutable tags or history
# outside the captured source view. Standalone HEAD discovery above remains
# real Git unless the source graph supplies its once-captured source SHA.
cat > "$root/bin/git" <<'SH'
#!/bin/sh
set -eu
case "$1" in
    describe)
        test "$#" = 6
        test "$2" = --tags
        test "$3" = --match
        test "$4" = 'v[0-9]*'
        test "$5" = --abbrev=0
        test "$6" = "$GITHUB_SHA"
        printf 'v0.0.0\n'
        ;;
    rev-list)
        test "$#" = 3
        test "$2" = --count
        test "$3" = "v0.0.0..$GITHUB_SHA"
        printf '1\n'
        ;;
    *) printf 'unexpected git fixture query\n' >&2; exit 94 ;;
esac
SH
chmod +x "$root/bin/git"

# Keep the fixture strict: unknown commands and altered query arguments
# must fail, rather than silently turning a new production read into green.
if PATH="$root/bin:$PATH" git status >/dev/null 2>&1; then
    printf 'Git fixture accepted an unknown command\n' >&2
    exit 1
fi
if PATH="$root/bin:$PATH" GITHUB_SHA="$source_sha" git describe --tags --match 'v[0-9]*' --abbrev=0 wrong-source >/dev/null 2>&1; then
    printf 'Git fixture accepted a different source\n' >&2
    exit 1
fi
if PATH="$root/bin:$PATH" GITHUB_SHA="$source_sha" git rev-list --count wrong-range >/dev/null 2>&1; then
    printf 'Git fixture accepted a different range\n' >&2
    exit 1
fi

# A minimal stand-in for only the jq queries prepare uses. GitHub runners
# supply jq; this also lets the test run on a machine without installing it.
cat > "$root/bin/jq" <<'PY'
#!/usr/bin/env python
import json, re, sys

# jq writes LF on every platform; this runs on Windows too, where the
# default text stream would hand the shell a carriage return before each
# newline and the step would delete a tag with a trailing `\r`.
sys.stdout.reconfigure(newline="\n")

args = sys.argv[1:]
query = args[-1]
data = json.load(sys.stdin)
if 'length > 0' in query:
    rows = [row for row in data['workflow_runs']
            if row.get('status') == 'completed' and row.get('conclusion') == 'success'
            and row.get('event') in ('push', 'workflow_dispatch')]
    sys.exit(0 if rows else 1)
elif query == 'length':
    print(len(data))
elif query == '.[0] // empty':
    if data:
        print(json.dumps(data[0], separators=(',', ':')))
elif query == '.tag_name':
    print(data['tag_name'])
elif query == '.status':
    print(data['status'])
elif query == '.target_commitish':
    print(data['target_commitish'])
elif query == '.[1] // empty':
    if len(data) > 1:
        print(json.dumps(data[1], separators=(',', ':')))
elif query == '.[2:][] | .tag_name':
    for row in data[2:]:
        print(row['tag_name'])
elif query == '.object.type':
    print(data['object']['type'])
elif query == '.object.sha':
    print(data['object']['sha'])
elif query.startswith('[.[]') and 'test("^v[0-9]")' in query:
    rows = [row for row in data if not row.get('draft', False)
            and re.match(r'v[0-9]', row.get('tag_name', ''))]
    rows.sort(key=lambda row: row['published_at'], reverse=True)
    if rows:
        print(json.dumps(rows[0], separators=(',', ':')))
elif query.startswith('[.[]'):
    rows = [row for row in data if not row.get('draft', False)
            and row.get('tag_name', '').startswith('nightly-')
            and re.fullmatch(r'[0-9a-f]{40}', row.get('target_commitish', ''))]
    rows.sort(key=lambda row: row['published_at'], reverse=True)
    print(json.dumps(rows, separators=(',', ':')))
else:
    sys.exit('unsupported jq mock query: ' + query)
PY
chmod +x "$root/bin/jq"

export MOCK_CI="$root/ci.json"
printf '%s\n' '{"workflow_runs":[{"status":"completed","conclusion":"success","event":"push"}]}' > "$MOCK_CI"

run_case() {
    name=$1
    event=$2
    requested=$3
    standing=$4
    published=$5
    expected_build=$6
    expected_publish=$7
    expected_cleanup=$8

    export MOCK_RELEASES="$root/releases-$name.json"
    export MOCK_STANDING=$standing
    if [ "$name" = pending ]; then
        printf '%s\n' '{"workflow_runs":[]}' > "$MOCK_CI"
    else
        printf '%s\n' '{"workflow_runs":[{"status":"completed","conclusion":"success","event":"push"}]}' > "$MOCK_CI"
    fi
    python - "$source_sha" "$other" "$published" "$MOCK_RELEASES" <<'PY'
import json, sys
source, other, published, output = sys.argv[1:5]
nightlies = []
for index, sha in enumerate(published.split(',')):
    if not sha:
        continue
    nightlies.append({
        "tag_name": "nightly-26110" + str(index + 1) + "-" + sha,
        "draft": False,
        "published_at": "2026-11-0" + str(index + 1) + "T00:00:00Z",
        "target_commitish": sha,
    })
with open(output, "w", encoding="utf-8") as f:
    json.dump(nightlies, f)
PY

    export GITHUB_EVENT_NAME=$event
    export GITHUB_REF=refs/heads/main
    export GITHUB_SHA=$source_sha
    export GITHUB_REPOSITORY=example/example
    export GITHUB_OUTPUT="$root/output-$name"
    export GITHUB_STEP_SUMMARY="$root/summary-$name"
    export INPUT_PUBLISH=$requested
    : > "$GITHUB_OUTPUT"
    : > "$GITHUB_STEP_SUMMARY"
    # The prepare step runs with `shell: bash` in the workflow, so the
    # extracted block runs under bash here too: a here-string is not POSIX.
    PATH="$root/bin:$PATH" GH_TOKEN=test bash "$root/prepare.sh"

    check() {
        key=$1
        wanted=$2
        grep -q "^$key=$wanted$" "$GITHUB_OUTPUT" || {
            printf '%s: expected %s=%s, got:\n' "$name" "$key" "$wanted" >&2
            cat "$GITHUB_OUTPUT" >&2
            exit 1
        }
    }
    check build "$expected_build"
    check publish "$expected_publish"
    check cleanup "$expected_cleanup"
    check source "$source_sha"
    if [ "$expected_build" = true ]; then
        check tag "nightly-$(date -u +%y%m%d)-$source_sha"
        grep -q '^baseline=v' "$GITHUB_OUTPUT"
    fi
}

run_case new schedule '' ahead "$other" true true false
run_case same schedule '' ahead "$source_sha" false true false
run_case pending schedule '' ahead "$other" false false false
run_case stale schedule '' behind "$other" false false false
run_case dry-run workflow_dispatch '' identical "$source_sha" true false false
run_case retention workflow_dispatch true identical "$other,aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab,$source_sha" false true true

# The retention step decides which published snapshots survive. Each case
# writes the list the step reads, the tag-ref answers it asks for, and the
# deletions it should reach, named by their position in the oldest-first
# list the fixture builder writes.
run_retention() {
    name=$1
    standing=$2
    published=$3
    curated=$4
    ref_kind=$5
    expected=$6

    export MOCK_RELEASES="$root/releases-$name.json"
    export MOCK_STANDING=$standing
    export MOCK_DELETIONS="$root/deletions-$name"
    export MOCK_TAG_REF="$root/tag-ref-$name.json"
    export MOCK_TAG_OBJECT="$root/tag-object-$name.json"
    : > "$MOCK_DELETIONS"
    rm -f "$MOCK_TAG_REF" "$MOCK_TAG_OBJECT"
    case "$ref_kind" in
        commit) printf '{"object":{"type":"commit","sha":"%s"}}\n' cccccccccccccccccccccccccccccccccccccccc > "$MOCK_TAG_REF" ;;
        tag)
            printf '{"object":{"type":"tag","sha":"%s"}}\n' dddddddddddddddddddddddddddddddddddddddd > "$MOCK_TAG_REF"
            printf '{"object":{"sha":"%s"}}\n' cccccccccccccccccccccccccccccccccccccccc > "$MOCK_TAG_OBJECT"
            ;;
    esac
    python - "$published" "$curated" "$MOCK_RELEASES" "$root/tags-$name" <<'PY'
import json, sys
published, curated, output, tags = sys.argv[1:5]
rows = []
names = []
for index, sha in enumerate(x for x in published.split(',') if x):
    tag = "nightly-2611" + str(index + 1) + "-" + sha
    names.append(tag)
    rows.append({
        "tag_name": tag,
        "draft": False,
        "published_at": "2026-11-%02dT00:00:00Z" % (10 + index),
        "target_commitish": sha,
    })
if curated:
    rows.append({
        "tag_name": curated,
        "draft": False,
        "published_at": "2026-11-02T07:33:42Z",
        "target_commitish": "main",
    })
with open(output, "w", encoding="utf-8") as file:
    json.dump(rows, file)
with open(tags, "w", encoding="utf-8") as file:
    file.write("\n".join(names) + ("\n" if names else ""))
PY
    PATH="$root/bin:$PATH" GH_TOKEN=test GITHUB_REPOSITORY=example/example \
        bash "$root/retain.sh"
    : > "$root/expected-$name"
    for index in $expected; do
        sed -n "${index}p" "$root/tags-$name" >> "$root/expected-$name"
    done
    sort "$root/expected-$name" -o "$root/expected-$name"
    sort "$MOCK_DELETIONS" -o "$root/deleted-$name"
    cmp -s "$root/expected-$name" "$root/deleted-$name" || {
        printf '%s: deletions differ from the expected set\n' "$name" >&2
        diff -u "$root/expected-$name" "$root/deleted-$name" >&2 || true
        exit 1
    }
}

sha1=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab
sha2=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaac
sha3=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaad
release=v0.0.15-Alpha-261102

# Three snapshots and no curated release: the cap deletes the oldest.
run_retention three behind "$sha1,$sha2,$sha3" '' commit 1
# The newest curated release contains the second snapshot's commit.
run_retention superseded ahead "$sha1,$sha2" "$release" commit 1
run_retention identical identical "$sha1,$sha2" "$release" commit 1
run_retention annotated ahead "$sha1,$sha2" "$release" tag 1
# The snapshot carries commits the release lacks: it stays.
run_retention newer behind "$sha1,$sha2" "$release" commit ''
run_retention diverged diverged "$sha1,$sha2" "$release" commit ''
# No curated release, no readable tag ref, or no answer from the compare:
# nothing beyond the cap, because a failed cleanup must not delete.
run_retention uncurated behind "$sha1,$sha2" '' commit ''
run_retention missing-ref ahead "$sha1,$sha2" "$release" missing ''
run_retention failed-compare error "$sha1,$sha2" "$release" commit ''
# The cap and the superseded rule act together, and the newest stays.
run_retention three-superseded ahead "$sha1,$sha2,$sha3" "$release" commit '1 2'

# The advisory parser accepts real advisory-shaped diagnostics, but a
# cargo-deny error without an advisory remains a checker failure.
repo=$(pwd)
python - "$repo" "$root" <<'PY'
import contextlib, io, json, os, pathlib, sys
repo, root = map(pathlib.Path, sys.argv[1:3])
os.chdir(root)
workflow = (repo / '.github/workflows/nightly.yml').read_text(encoding='utf-8')
code = 'import json, sys\n' + workflow.split('          import json, sys\n', 1)[1].split('\n          PY\n', 1)[0]
code = '\n'.join(line[10:] if line.startswith('          ') else line for line in code.splitlines())
advisory = {
    'fields': {
        'advisory': {'id': 'RUSTSEC-TEST-0001', 'package': 'example', 'title': 'example advisory'},
        'graphs': [{'Krate': {'version': '1.0.0'}}],
        'notes': ['Solution: upgrade to 1.0.1'],
    },
    'type': 'diagnostic',
}
(root / 'deny.json').write_text(json.dumps(advisory) + '\n', encoding='utf-8')
out = io.StringIO()
with contextlib.redirect_stdout(out):
    exec(compile(code, 'nightly-advisories', 'exec'), {'__name__': '__main__', 'sys': sys})
(root / 'advisories.tsv').write_text(out.getvalue(), encoding='utf-8')
assert len(out.getvalue().splitlines()) == 1
(root / 'deny.json').write_text(json.dumps({'fields': {'severity': 'error', 'message': 'offline'}, 'type': 'diagnostic'}) + '\n', encoding='utf-8')
try:
    exec(compile(code, 'nightly-advisories', 'exec'), {'__name__': '__main__', 'sys': sys})
except SystemExit as error:
    assert error.code, 'checker failure was swallowed'
else:
    raise AssertionError('a checker failure became a tracked advisory')
print('advisory parser scenarios passed')
PY

printf '%s\n' 'nightly prepare and retention scenarios passed'
