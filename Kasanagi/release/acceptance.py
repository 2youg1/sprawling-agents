# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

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
REQUIRED = {f"A{number}" for number in range(1, 10)} | {"security-review"}
ARCHIVE_LIMIT = 32 * 1024 * 1024
REPORT_LIMIT = 2 * 1024 * 1024


def github(path):
    repository = os.environ["GITHUB_REPOSITORY"]
    request = Request(f"https://api.github.com/repos/{repository}/actions/{path}")
    request.add_unredirected_header("Authorization", f"Bearer {os.environ['GH_TOKEN']}")
    return urlopen(request, timeout=20)


def action_metadata(path):
    with github(path) as response:
        return json.load(response)


def archived_reports(artifact_id, receipts):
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
            content = archive.read(entry)
            if not content.decode("utf-8").strip() or hashlib.sha256(content).hexdigest() != receipt["sha256"]:
                raise ValueError(f"{name}: {report} is blank or does not match its reviewed SHA-256 digest")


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
    subprocess.run(["git", "diff", "--quiet", source, "HEAD", "--", ".",
                    f":(exclude){EVIDENCE.as_posix()}"], check=True)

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
        archived_reports(artifact_id, receipts)

    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
        output.write("accepted=true\n")
        output.write("authorized=true\n")


if __name__ == "__main__":
    approve()
