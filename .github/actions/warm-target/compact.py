# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import json
from pathlib import Path
import shutil
import sys


def compact(inventory):
    build = (inventory.parent / "debug" / "build").resolve(strict=True)
    live = set()
    exported = set()
    finished = False
    with inventory.open(encoding="utf-8") as messages:
        for line in messages:
            message = json.loads(line)
            reason = message["reason"]
            if reason == "build-finished":
                finished = message["success"]
            if reason == "compiler-artifact":
                paths = message["filenames"]
            elif reason == "build-script-executed":
                paths = [message["out_dir"]]
            else:
                continue
            for filename in paths:
                path = Path(filename).resolve()
                if path.is_relative_to(build):
                    parts = path.relative_to(build).parts
                    if len(parts) < 3 or parts[2] != "out":
                        raise ValueError(f"Unrecognized Cargo build unit at {path}")
                    live.add(build / parts[0] / parts[1])
                else:
                    exported.add(path)
    if not finished or not live:
        raise ValueError(f"Expected the completed archive's Cargo messages in {inventory}")

    for artifact in exported:
        for unit_file in build.glob(f"*/*/out/{artifact.name}"):
            if unit_file.samefile(artifact):
                live.add(unit_file.parent.parent)

    retired = 0
    for unit in build.glob("*/*"):
        if unit not in live and unit.resolve() == unit and (unit / "fingerprint").is_dir():
            shutil.rmtree(unit)
            retired += 1
    print(f"Warm target: {len(live)} live Cargo units, {retired} superseded units removed")


if __name__ == "__main__":
    compact(Path(sys.argv[1]))
