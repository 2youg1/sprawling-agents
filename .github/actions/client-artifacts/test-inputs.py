# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
from pathlib import Path
import tarfile


MODULES = Path("RefRain/node_modules")
BUNDLE = Path("Sprawling/app/web-dist")


def packages(modules, scoped=False):
    for package in sorted(modules.iterdir()):
        if package.name.startswith(".") or not package.is_dir():
            continue
        if not scoped and package.name.startswith("@"):
            yield from packages(package, scoped=True)
            continue
        if (package / "package.json").is_file():
            yield package
        nested = package / "node_modules"
        if nested.is_dir():
            yield from packages(nested)


def pack(destination):
    root = MODULES.resolve(strict=True)
    bundle_root = BUNDLE.resolve(strict=True)
    installed = list(packages(MODULES))
    if not installed or not (BUNDLE / "index.html").is_file():
        raise ValueError("Build the real RefRain bundle and installed package tree first.")
    with tarfile.open(destination, "w:gz", compresslevel=6, dereference=True) as archive:
        for package in installed:
            for path in sorted(package.iterdir()):
                name = path.name.casefold()
                licence = name.startswith(("license", "licence", "copying", "notice"))
                if name != "package.json" and not licence:
                    continue
                if not path.is_file():
                    continue
                if not path.resolve(strict=True).is_relative_to(root):
                    raise ValueError(f"Client test input is outside the installed tree: {path}")
                archive.add(path, arcname=path.as_posix(), recursive=False)
        def inside_bundle(member):
            if not Path(member.name).resolve(strict=True).is_relative_to(bundle_root):
                raise ValueError(f"Client test input is outside the built bundle: {member.name}")
            return member

        archive.add(BUNDLE, arcname=BUNDLE.as_posix(), filter=inside_bundle)


def unpack(source):
    with tarfile.open(source, "r:gz") as archive:
        for member in archive.getmembers():
            path = Path(member.name)
            allowed = path.is_relative_to(MODULES) or path.is_relative_to(BUNDLE)
            if ".." in path.parts or not allowed or not (member.isfile() or member.isdir()):
                raise ValueError(f"Unexpected client test input: {member.name}")
        archive.extractall(filter="data")
    if not MODULES.is_dir() or not (BUNDLE / "index.html").is_file():
        raise ValueError("The artifact lacks the installed package metadata or client bundle.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Transfer client test inputs within one CI run.")
    parser.add_argument("operation", choices=("pack", "unpack"))
    parser.add_argument("archive", type=Path)
    args = parser.parse_args()
    (pack if args.operation == "pack" else unpack)(args.archive)
