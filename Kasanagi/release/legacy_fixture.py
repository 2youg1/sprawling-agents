# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess


VERSION = "0.0.1-Pre-alpha-260913"
MESSAGES = ("Synthetic legacy paragraph 在旧版中保存", "Second paragraph from the legacy relay")


def project_hashes(root):
    return {
        str(file.relative_to(root)): hashlib.sha256(file.read_bytes()).hexdigest()
        for file in root.rglob("*") if file.is_file()
    }


def fixture(directory):
    directory.mkdir(parents=True, exist_ok=False)
    install = directory / "legacy-npm"
    subprocess.run([
        "npm", "install", "--ignore-scripts", "--no-audit", "--no-fund",
        "--cache", str(directory / "npm-cache"), "--prefix", str(install),
        "--registry", "https://registry.npmjs.org", f"@kasanagi/cli@{VERSION}",
    ], check=True, timeout=120)
    executable = install / "node_modules" / ".bin" / "kusanagi"

    def run(endpoint, *arguments, data=None):
        return subprocess.run([str(executable), "--root", str(directory / endpoint), *arguments],
                              cwd=directory, input=data, capture_output=True, check=True, timeout=30)

    invitation = json.loads(run("alice", "--json", "invite", "--name", "bob", "--waypoint",
                                str(directory / "relay")).stdout)["invite"]
    run("bob", "join", "--name", "alice", data=f"{invitation}\n".encode())
    for message in MESSAGES:
        run("alice", "send", "--to", "bob", message)
    read = json.loads(run("bob", "--json", "read", "--from", "alice").stdout)
    if tuple(entry["text"] for entry in read["segments"]) != MESSAGES:
        raise ValueError("The pinned old npm release did not read the fixture messages")
    export = run("bob", "export")
    keys = re.findall(rb"(?m)^\s*([0-9a-f]{64})\s*$", export.stderr)
    if len(keys) != 1 or not export.stdout.startswith(b"KSNB\x04"):
        raise ValueError("The pinned old release used an unexpected export format")
    (directory / "archive.ksnb").write_bytes(export.stdout)
    (directory / "recovery.txt").write_bytes(keys[0])
    run("restored", "import", data=keys[0] + b"\n" + export.stdout)
    restored = json.loads(run("restored", "--json", "read", "--from", "alice").stdout)
    if tuple(entry["text"] for entry in restored["segments"]) != MESSAGES:
        raise ValueError("The old npm release failed to reread the restored synthetic history")

    tampered = directory / "tampered-relay"
    shutil.copytree(directory / "relay", tampered)
    for file in tampered.glob("*/*/*"):
        if file.is_file():
            ciphertext = bytearray(file.read_bytes())
            ciphertext[-1] ^= 1
            file.write_bytes(ciphertext)
    inventory = {name: project_hashes(directory / name) for name in ("bob", "relay")}
    (directory / "inventory.json").write_text(json.dumps(inventory), encoding="utf-8")
    print(f"Verified the old npm install, export and rollback read for {VERSION}.")


def main():
    parser = argparse.ArgumentParser(description="Generate a synthetic fixture through the pinned old npm package")
    parser.add_argument("directory", type=Path)
    parser.add_argument("--verify-unchanged", action="store_true")
    args = parser.parse_args()
    directory = args.directory.resolve()
    if args.verify_unchanged:
        inventory = json.loads((directory / "inventory.json").read_text(encoding="utf-8"))
        if any(project_hashes(directory / name) != expected for name, expected in inventory.items()):
            raise ValueError("The original legacy endpoint or relay files were rewritten")
        print("Legacy endpoint and relay checksums stayed unchanged.")
    else:
        fixture(directory)


if __name__ == "__main__":
    main()
