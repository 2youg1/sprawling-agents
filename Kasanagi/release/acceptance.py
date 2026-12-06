# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import tomllib
from urllib.request import Request, urlopen
from zipfile import ZipFile


EVIDENCE = Path("docs/maintain/kasanagi-release-evidence.json")
REPORTS = "kasanagi-release-reports"
REQUIRED = {f"A{number}" for number in range(1, 10)} | {"security-review"}
ARCHIVE_LIMIT = 32 * 1024 * 1024
REPORT_LIMIT = 2 * 1024 * 1024
LOCKFILES = {"Cargo.lock", "Kasanagi/desktop/Cargo.lock", "Kasanagi/probes/mcp/Cargo.lock",
             "Kasanagi/probes/mls/Cargo.lock"}
MANIFESTS = {"Cargo.toml", "Kasanagi/Cargo.toml", "Kasanagi/desktop/Cargo.toml",
             "Kasanagi/probes/mcp/Cargo.toml", "Kasanagi/probes/mls/Cargo.toml"}
RELEASE_DOCS = {".github/release-notes.md", "README.md", "README.zh-CN.md", "docs/CHANGELOG.md",
                "docs/start/getting-started.md", "docs/start/getting-started.zh-CN.md"}
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"


def github(path):
    repository = os.environ["GITHUB_REPOSITORY"]
    request = Request(f"https://api.github.com/repos/{repository}/actions/{path}")
    request.add_unredirected_header("Authorization", f"Bearer {os.environ['GH_TOKEN']}")
    return urlopen(request, timeout=20)


def action_metadata(path):
    with github(path) as response:
        return json.load(response)


def report_digest(content, name, source):
    if not 0 < len(content) <= REPORT_LIMIT:
        raise ValueError(f"{name} must be a nonempty UTF-8 report of at most 2 MiB")
    lines = content.decode("utf-8").splitlines()
    if (lines[:3] != [f"Case: {name}", f"Source: {source}", "Result: pass"]
            or not any(line.strip() for line in lines[3:])):
        raise ValueError(f"{name} must explicitly record a pass for the reviewed source and include a report body")
    return hashlib.sha256(content).hexdigest()


def stage_reports(commit, directory):
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise ValueError("The report source must be a complete Git commit SHA")
    subprocess.run(["git", "fetch", "--no-tags", "--depth=1", "origin", commit], check=True)
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    reviewed = subprocess.check_output(["git", "show", f"{commit}:{REPORTS}/source.txt"], text=True)
    if reviewed.strip() != source:
        raise ValueError("The reviewed reports name a different source than this candidate")
    directory.mkdir(parents=True)
    for name in sorted(REQUIRED):
        report = f"{name}.md"
        content = subprocess.check_output(["git", "show", f"{commit}:{REPORTS}/{report}"])
        report_digest(content, name, source)
        (directory / report).write_bytes(content)


def receipt_manifest(directory, artifact_id):
    if artifact_id <= 0:
        raise ValueError("The reports must reference an uploaded Actions artifact by ID")
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    cases = {}
    for name in sorted(REQUIRED):
        report = f"{name}.md"
        cases[name] = {"artifact": artifact_id, "report": report,
                       "sha256": report_digest((directory / report).read_bytes(), name, source),
                       "result": "pass"}
    return {"source": source, "cases": cases}


def archived_reports(artifact_id, source, receipts):
    with github(f"artifacts/{artifact_id}/zip") as response:
        data = response.read(ARCHIVE_LIMIT + 1)
    if len(data) > ARCHIVE_LIMIT:
        raise ValueError(f"Acceptance evidence artifact {artifact_id} exceeds the archive size limit")

    with ZipFile(io.BytesIO(data)) as archive:
        members = archive.namelist()
        if len(members) > 512 or len(members) != len(set(members)):
            raise ValueError(f"Acceptance evidence artifact {artifact_id} has too many or duplicate members")
        for name, receipt in receipts:
            report = receipt["report"]
            if report not in members:
                raise ValueError(f"{name}: evidence archive {artifact_id} does not contain {report}")
            entry = archive.getinfo(report)
            if entry.is_dir() or not 0 < entry.file_size <= REPORT_LIMIT:
                raise ValueError(f"{name}: {report} must be a nonempty report of at most 2 MiB")
            if report_digest(archive.read(entry), name, source) != receipt["sha256"]:
                raise ValueError(f"{name}: {report} does not match its reviewed SHA-256 digest")


def git_toml(revision, path):
    return tomllib.loads(subprocess.check_output(["git", "show", f"{revision}:{path}"], text=True))


def normalize_manifest(manifest, workspace_version, *, reviewed):
    workspace = manifest.get("workspace", {})
    if workspace.get("package", {}).get("version") == workspace_version:
        workspace["package"]["version"] = "<workspace version>"
    tables = [workspace.get("dependencies", {}), manifest.get("dependencies", {})]
    tables.extend(target.get("dependencies", {}) for target in manifest.get("target", {}).values())
    for dependencies in tables:
        for name, dependency in dependencies.items():
            if isinstance(dependency, dict) and "path" in dependency:
                if dependency.get("version") == f"={workspace_version}":
                    dependency["version"] = "<workspace version pin>"
                continue
            if not reviewed:
                continue
            if isinstance(dependency, str):
                dependencies[name] = {"version": "<registry version>"}
            elif not {"git", "registry"} & dependency.keys() and "version" in dependency:
                dependency["version"] = "<registry version>"
    return manifest


def normalize_lockfile(lockfile, workspace_version, *, reviewed):
    packages = lockfile.get("package", [])
    local = {package["name"] for package in packages
             if "source" not in package and package["version"] == workspace_version}
    if reviewed:
        packages = [package for package in packages if package.get("source") != CRATES_IO]
        lockfile["package"] = packages
    for package in packages:
        if "source" not in package and package["version"] == workspace_version:
            package["version"] = "<workspace version>"
        if reviewed:
            package.pop("dependencies", None)
        for index, dependency in enumerate(package.get("dependencies", [])):
            name, _, version = dependency.partition(" ")
            if name in local and version == workspace_version:
                package["dependencies"][index] = f"{name} <workspace version>"
    return lockfile


def changes_between(source, candidate):
    changes = subprocess.check_output(["git", "diff", "--raw", "--no-renames", "-z", source, candidate,
                                       "--", ".", f":(exclude){EVIDENCE.as_posix()}"], text=True).split("\0")
    return list(zip(changes[:-1:2], changes[1::2], strict=True))


def within_reuse_scope(source, candidate, changes, *, reviewed):
    if not changes:
        return True
    old_version = git_toml(source, "Cargo.toml")["workspace"]["package"]["version"]
    new_version = git_toml(candidate, "Cargo.toml")["workspace"]["package"]["version"]
    for metadata, path in changes:
        old_mode, new_mode, _, _, status = metadata[1:].split()
        refrain_stylesheet = path.startswith("RefRain/src/") and path.endswith(".css")
        if (path in RELEASE_DOCS or refrain_stylesheet) and {old_mode, new_mode} <= {"000000", "100644"}:
            continue
        if status != "M" or (old_mode, new_mode) != ("100644", "100644"):
            return False
        if path in MANIFESTS:
            normalize = normalize_manifest
        elif path in LOCKFILES:
            normalize = normalize_lockfile
        elif reviewed and path.endswith(".rs") and (path == "Kasanagi/desktop/src/views.rs"
                                                   or path.startswith("Kasanagi/desktop/src/views/")):
            continue
        else:
            return False
        if (normalize(git_toml(source, path), old_version, reviewed=reviewed)
                != normalize(git_toml(candidate, path), new_version, reviewed=reviewed)):
            return False
    return True


def check_reuse(source, decision):
    changes = changes_between(source, "HEAD")
    if not changes:
        return "exact source"
    if within_reuse_scope(source, "HEAD", changes, reviewed=False):
        return "workspace version, release notes or RefRain stylesheets"
    if decision is None:
        return None

    reviewed = decision["source"]
    if not re.fullmatch(r"[0-9a-f]{40}", reviewed) or not decision["reason"].strip():
        raise ValueError("Acceptance reuse needs the reviewed candidate SHA and a reason")
    subprocess.run(["git", "fetch", "--no-tags", "--depth=1", "origin", reviewed], check=True)
    if (within_reuse_scope(source, reviewed, changes_between(source, reviewed), reviewed=True)
            and within_reuse_scope(reviewed, "HEAD", changes_between(reviewed, "HEAD"), reviewed=False)):
        return f"dependency or presentation review at {reviewed}"
    return None


def approve():
    exception_tag = re.fullmatch(r"refs/tags/v(0\.19\.0)-[0-9]{6}", os.environ.get("GITHUB_REF", ""))
    if (exception_tag is not None
            and os.environ.get("GITHUB_REPOSITORY") == "2youg1/sprawling-agents"
            and os.environ.get("GITHUB_EVENT_NAME") == "push"):
        manifest = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))
        if manifest["workspace"]["package"]["version"] == exception_tag[1]:
            print("::warning::v0.19.0 is authorized without A1–A9 acceptance or independent security review.")
            with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
                output.write("authorized=true\n")
            return
    if not EVIDENCE.exists():
        print(f"::notice::Kasanagi packages remain candidates until {EVIDENCE} records A1–A9 and security review evidence.")
        return
    evidence = json.loads(EVIDENCE.read_text(encoding="utf-8"))
    source = evidence["source"]
    if not re.fullmatch(r"[0-9a-f]{40}", source):
        raise ValueError("The accepted source must be a complete Git commit SHA")
    subprocess.run(["git", "fetch", "--no-tags", "--depth=1", "origin", source], check=True)
    basis = check_reuse(source, evidence.get("reuse"))
    if basis is None:
        print(f"::notice::Kasanagi remains a candidate because changes since {source} require new acceptance evidence.")
        return

    cases = evidence["cases"]
    if set(cases) != REQUIRED:
        raise ValueError("Release evidence must cover A1–A9 and the independent security review")
    artifacts = {}
    reports = set()
    for name, receipt in cases.items():
        artifact_id = receipt["artifact"]
        report = receipt["report"]
        if receipt["result"] != "pass" or not re.fullmatch(r"[0-9a-f]{64}", receipt["sha256"]):
            raise ValueError(f"{name} must record a pass and the report's SHA-256 digest")
        if type(artifact_id) is not int or artifact_id <= 0:
            raise ValueError(f"{name} must reference an Actions artifact by its numeric ID")
        path = PurePosixPath(report)
        if (not path.parts or path.is_absolute() or ".." in path.parts
                or "\\" in report or (artifact_id, report) in reports):
            raise ValueError(f"{name} must identify its own report file in the acceptance evidence")
        reports.add((artifact_id, report))
        artifacts.setdefault(artifact_id, []).append((name, receipt))

    verified_runs = set()
    for artifact_id, receipts in artifacts.items():
        artifact = action_metadata(f"artifacts/{artifact_id}")
        run = artifact["workflow_run"]
        if (artifact["expired"] or not 0 < artifact["size_in_bytes"] <= ARCHIVE_LIMIT
                or run["head_sha"] != source
                or run["head_repository_id"] != int(os.environ["GITHUB_REPOSITORY_ID"])):
            raise ValueError(f"Artifact {artifact_id} must be an available evidence archive for {source}")
        if run["id"] not in verified_runs:
            workflow = action_metadata(f"runs/{run['id']}")
            if workflow["conclusion"] != "success" or workflow["event"] not in {"push", "workflow_dispatch"}:
                raise ValueError(f"Artifact {artifact_id} must come from a successful push or dispatch run")
            verified_runs.add(run["id"])
        archived_reports(artifact_id, source, receipts)

    print(f"Kasanagi acceptance verified against {source} ({basis}).")
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
        output.write("accepted=true\n")
        output.write("authorized=true\n")


def main():
    parser = argparse.ArgumentParser(description="Prepare or verify Kasanagi release evidence")
    commands = parser.add_subparsers(dest="command")
    stage = commands.add_parser("stage-reports")
    stage.add_argument("commit")
    stage.add_argument("directory", type=Path)
    manifest = commands.add_parser("manifest")
    manifest.add_argument("directory", type=Path)
    manifest.add_argument("artifact_id", type=int)
    args = parser.parse_args()
    if args.command == "stage-reports":
        stage_reports(args.commit, args.directory)
    elif args.command == "manifest":
        print(json.dumps(receipt_manifest(args.directory, args.artifact_id), indent=2))
    else:
        approve()


if __name__ == "__main__":
    main()
