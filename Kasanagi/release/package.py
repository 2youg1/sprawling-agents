# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
import base64
from functools import cache
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import tarfile
import tempfile
import time
import tomllib
from urllib.error import HTTPError, URLError
from urllib.parse import quote, urlparse
from urllib.request import urlopen
from zipfile import ZIP_DEFLATED, ZipFile


ROOT = Path(__file__).resolve().parents[2]
NPM_NAME = "@kasanagi/cli"
NPM_REGISTRY = "https://registry.npmjs.org"
PLATFORMS = {
    "linux-x64": "x86_64-unknown-linux-gnu",
    "darwin-arm64": "aarch64-apple-darwin",
    "win32-x64": "x86_64-pc-windows-msvc",
}
NPM = "npm.cmd" if os.name == "nt" else "npm"


def run(*args, **kwargs):
    return subprocess.run(args, check=True, text=True, **kwargs)


def metadata():
    cargo = run("cargo", "metadata", "--format-version", "1", "--no-deps", "--locked",
                cwd=ROOT, capture_output=True)
    return next(pkg for pkg in json.loads(cargo.stdout)["packages"] if pkg["name"] == "kasanagi")


def write_native_notices(directory, platform, *, desktop=False):
    manifests = [ROOT / "Kasanagi" / "Cargo.toml"]
    if desktop:
        manifests.append(ROOT / "Kasanagi" / "desktop" / "Cargo.toml")
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).expanduser()
    registry = cargo_home / "registry" / "src"
    noticed = {}
    for manifest in manifests:
        dependencies = run("cargo", "tree", "--locked", "--manifest-path", str(manifest),
                           "--target", PLATFORMS[platform], "--edges", "normal", "--prefix", "none",
                           "--format", "{p}|{l}", cwd=ROOT, capture_output=True)
        for line in dependencies.stdout.splitlines():
            package, _, license_expression = line.partition("|")
            name, version, *_ = package.split()
            if name not in {"kasanagi", "kasanagi-desktop"}:
                noticed[f"{name}-{version.removeprefix('v')}"] = license_expression.removesuffix(" (*)")

    with (directory / "THIRD-PARTY-NOTICES.txt").open("w", encoding="utf-8", newline="\n") as output:
        output.write("Kasanagi Cargo normal dependency notices\n")
        for package, license_expression in sorted(noticed.items()):
            sources = sorted(registry.glob(f"*/{package}/Cargo.toml"))
            if len(sources) != 1:
                raise ValueError(f"Expected a single downloaded registry source for {package}")
            notices = sorted(path for path in sources[0].parent.iterdir() if path.is_file() and
                             path.name.upper().startswith(("LICENSE", "LICENCE", "NOTICE", "COPYRIGHT", "UNLICENSE")))
            declared = tomllib.loads(sources[0].read_text(encoding="utf-8"))["package"]
            if declared.get("license-file"):
                supplied = (sources[0].parent / declared["license-file"]).resolve()
                if not supplied.is_relative_to(sources[0].parent.resolve()) or not supplied.is_file():
                    raise ValueError(f"Invalid published license-file for {package}")
                if supplied not in notices:
                    notices.append(supplied)
            if not license_expression and not notices:
                raise ValueError(f"No declared license or notice for {package}")
            output.write(f"\n{package} · {license_expression}\n")
            if notices:
                for notice in notices:
                    output.write(f"\n{notice.name}\n{notice.read_text(encoding='utf-8')}\n")
            else:
                for reference, body in upstream_notices(sources[0], declared, license_expression):
                    output.write(f"\n{reference}\n{body}\n")


def upstream_notices(manifest, package, expression):
    registry_source = f"https://crates.io/crates/{package['name']}/{package['version']}"
    declaration = [(registry_source, f"Registry source declares {expression}. No license text was present in the packaged source. Verify the required upstream notice before release.")]
    vcs_path = manifest.with_name(".cargo_vcs_info.json")
    if not vcs_path.is_file():
        return declaration
    repo = urlparse(package.get("repository", ""))
    vcs = json.loads(vcs_path.read_text(encoding="utf-8"))
    revision = vcs["git"]["sha1"]
    identity = repo.path.strip("/").split("/")[:2]
    if (repo.hostname != "github.com" or len(identity) != 2
            or any(not re.fullmatch(r"[A-Za-z0-9_.-]+", item) for item in identity)
            or not re.fullmatch(r"[a-f0-9]{40}", revision)):
        return declaration
    identity[1] = identity[1].removesuffix(".git")
    source = "/".join([*identity, revision])
    if expression == "MPL-2.0":
        return [(f"MPL-2.0, https://github.com/{'/'.join(identity)}/tree/{revision}",
                 (ROOT / "LICENSE").read_text(encoding="utf-8"))]
    return downloaded_notices(source) or declaration


@cache
def downloaded_notices(source):
    found = []
    for name in ("LICENSE", "LICENSE-MIT", "LICENSE-APACHE"):
        url = f"https://raw.githubusercontent.com/{source}/{name}"
        try:
            with urlopen(url, timeout=15) as response:
                body = response.read(524_289)
        except HTTPError as error:
            if error.code not in {403, 404}:
                raise
            continue
        except URLError:
            continue
        if not body or len(body) > 524_288:
            raise ValueError(f"Unexpected license notice size at {url}")
        found.append((url, body.decode("utf-8")))
    return found


def pack(args):
    package = metadata()
    basename = "kusanagi.exe" if args.platform == "win32-x64" else "kusanagi"
    if args.binary.name != basename:
        raise ValueError(f"Expected the native binary {basename}, got {args.binary.name}")
    args.out.mkdir(parents=True, exist_ok=True)
    out = args.out.resolve()
    common = {key: package[key] for key in ("version", "description", "license")}
    common.update(repository={"type": "git", "url": f"git+{package['repository']}.git"},
                  publishConfig={"access": "public", "registry": NPM_REGISTRY})
    for platform in (args.platform, None):
        with tempfile.TemporaryDirectory(dir=out) as staging:
            directory = Path(staging)
            manifest = dict(common, name=NPM_NAME)
            if platform is None:
                manifest.update(bin={"kusanagi": "bin.js"}, files=["bin.js"],
                                optionalDependencies={f"{NPM_NAME}-{item}": package["version"]
                                                      for item in PLATFORMS})
                shim = Path(__file__).with_name("bin.js").read_text(encoding="utf-8")
                (directory / "bin.js").write_text(f"#!/usr/bin/env node\n{shim}", encoding="utf-8", newline="\n")
                (directory / "bin.js").chmod(0o755)
            else:
                operating_system, architecture = platform.split("-")
                manifest.update(name=f"{NPM_NAME}-{platform}", os=[operating_system],
                                cpu=[architecture], files=[f"bin/{basename}", "THIRD-PARTY-NOTICES.txt"])
                if operating_system == "linux":
                    manifest["libc"] = ["glibc"]
                (directory / "bin").mkdir()
                binary = Path(shutil.copy2(args.binary, directory / "bin"))
                binary.chmod(0o755)
                write_native_notices(directory, platform)
            shutil.copy2(ROOT / "LICENSE", directory)
            shutil.copy2(ROOT / "Kasanagi" / "README.md", directory)
            (directory / "package.json").write_text(json.dumps(manifest, indent=2) + "\n",
                                                    encoding="utf-8")
            run(NPM, "pack", "--ignore-scripts", "--cache", str(directory / "cache"),
                "--pack-destination", str(out), cwd=directory)


def pack_desktop(args):
    args.out.mkdir(parents=True, exist_ok=True)
    version = metadata()["version"]
    name = f"kasanagi-desktop-{version}-{args.platform}"
    with tempfile.TemporaryDirectory(dir=args.out.resolve()) as temporary:
        directory = Path(temporary)
        if args.platform == "darwin-arm64":
            contents = directory / "Kasanagi.app" / "Contents"
            executable = contents / "MacOS" / "Kasanagi"
            executable.parent.mkdir(parents=True)
            with (contents / "Info.plist").open("wb") as info:
                plistlib.dump({"CFBundleName": "Kasanagi", "CFBundleExecutable": "Kasanagi",
                               "CFBundleIdentifier": "io.github.2youg1.kasanagi",
                               "CFBundlePackageType": "APPL", "CFBundleShortVersionString": version}, info)
        else:
            executable = directory / ("Kasanagi.exe" if args.platform == "win32-x64" else "Kasanagi")
        shutil.copy2(args.binary, executable)
        executable.chmod(0o755)
        companion = executable.with_name("kusanagi.exe" if args.platform == "win32-x64" else "kusanagi")
        shutil.copy2(args.mcp_binary, companion)
        companion.chmod(0o755)
        shutil.copy2(ROOT / "LICENSE", directory)
        shutil.copy2(ROOT / "Kasanagi" / "README.md", directory)
        write_native_notices(directory, args.platform, desktop=True)
        with ZipFile(args.out / f"{name}.zip", "w", compression=ZIP_DEFLATED) as archive:
            for file in sorted(directory.rglob("*")):
                if file.is_file():
                    archive.write(file, file.relative_to(directory))


def smoke_command(command, directory, version):
    env = os.environ.copy()
    env.pop("KASANAGI_SESSION", None)
    for key in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "XDG_CONFIG_HOME", "XDG_DATA_HOME"):
        env[key] = str(directory)
    guide = subprocess.run([*command, "--help"], input="", cwd=directory, env=env,
                           capture_output=True, timeout=30, text=True)
    directions = ("kusanagi --help", "Create Project", "Open Project", "empty argument list",
                  "tools/list returns no tools")
    if (guide.returncode != 0 or guide.stderr
            or any(direction not in guide.stdout for direction in directions)):
        raise ValueError(f"The installed executable did not explain its entry points: {guide}")
    request = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "kasanagi-package-check", "version": "1"},
        }},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
        {"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {
            "name": "publish", "arguments": {"grant": "caller-supplied"},
        }},
    ]
    ping = json.dumps({"jsonrpc": "2.0", "id": 4, "method": "ping"})

    def exchange(payload):
        process = run(*command, input=payload, cwd=directory, env=env,
                      capture_output=True, timeout=30)
        if process.stderr:
            raise ValueError(f"Unexpected diagnostics from the installed MCP server: {process.stderr}")
        return [json.loads(line) for line in process.stdout.splitlines()]

    frames = exchange("".join(json.dumps(frame) + "\n" for frame in request) + ping)
    if len(frames) != 3 or any(frame.get("jsonrpc") != "2.0" for frame in frames):
        raise ValueError(f"The installed MCP server returned unexpected frames: {frames}")
    initialization, tool_list, refusal = frames
    if (initialization.get("id") != 1
            or initialization["result"]["protocolVersion"] != "2025-06-18"
            or initialization["result"]["serverInfo"]["name"] != "kusanagi"
            or initialization["result"]["serverInfo"]["version"] != version):
        raise ValueError(f"Unexpected MCP initialization: {initialization}")
    if tool_list != {"jsonrpc": "2.0", "id": 2, "result": {"tools": []}}:
        raise ValueError(f"Unexpected MCP tool list: {tool_list}")
    if (refusal.get("id") != 3 or "result" in refusal or refusal["error"]["code"] != -32602
            or refusal["error"]["data"]["code"] != "E_GATE_DENIED"
            or "tools/list" not in refusal["error"]["data"]["recovery"]):
        raise ValueError(f"Unexpected MCP tool refusal: {refusal}")
    if exchange("") != []:
        raise ValueError("The installed MCP server replied to empty stdin")

    limit = 65_536
    frames = exchange(" " * (limit + 1) + "\n" + ping + "\n")
    if (len(frames) != 1 or frames[0].get("jsonrpc") != "2.0" or frames[0]["id"] is not None
            or frames[0]["error"]["code"] != -32003
            or frames[0]["error"]["data"]["maxFrameBytes"] != limit):
        raise ValueError(f"The installed MCP server did not close after an oversized frame: {frames}")

    for arguments in (["send"], ["--help", "send"]):
        legacy = subprocess.run([*command, *arguments], input="", cwd=directory, env=env,
                                capture_output=True, timeout=30, text=True)
        if legacy.returncode != 1 or legacy.stdout or legacy.stderr:
            raise ValueError(f"The installed MCP server did not silently reject these arguments: {legacy}")
    print(f"{command[0]}: help, MCP negotiation, empty tools, refusal, EOF, frame limit "
          "and argument rejection passed",
          flush=True)


def tar_metadata(archive):
    with tarfile.open(archive, "r:gz") as tar:
        return json.load(tar.extractfile("package/package.json"))


def npm_smoke(args):
    root = args.root.resolve()
    packages = [str(root)]
    flags = ["--registry", NPM_REGISTRY]
    manifest = tar_metadata(root)
    version = manifest["version"]
    platform_name = f"{NPM_NAME}-{args.platform}"
    platform_version = manifest["optionalDependencies"][platform_name]
    if args.platform_tar is not None:
        platform = args.platform_tar.resolve()
        native = tar_metadata(platform)
        if (native["name"], native["version"]) != (platform_name, platform_version):
            raise ValueError(f"The native npm package does not match {platform_name}@{platform_version}")
        packages.append(str(platform))
        flags.append("--offline")
    with tempfile.TemporaryDirectory(dir=root.parent) as temporary:
        directory = Path(temporary)
        prefix = directory / "install"
        run(NPM, "install", "--ignore-scripts", "--include=optional", "--no-audit",
            "--no-fund", "--cache", str(directory / "cache"), "--prefix", str(prefix),
            *flags, *packages, cwd=directory)
        shims = prefix / "node_modules" / ".bin"
        if os.name == "nt":
            command = ["cmd.exe", "/d", "/c", str((shims / "kusanagi.cmd").relative_to(directory))]
        else:
            command = [str(shims / "kusanagi")]
        smoke_command(command, directory, version)


def cargo_smoke(args):
    args.out.mkdir(parents=True, exist_ok=True)
    version = metadata()["version"]
    target = args.out.resolve()
    run("cargo", "package", "--locked", "-p", "kasanagi", "--target-dir", str(target),
        *("--allow-dirty",) if args.allow_dirty else (), cwd=ROOT)
    archive = target / "package" / f"kasanagi-{version}.crate"
    if archive.stat().st_size > 10_485_760:
        raise ValueError(f"{archive} exceeds the crates.io 10 MiB upload limit")
    with tempfile.TemporaryDirectory(dir=target) as temporary:
        directory = Path(temporary)
        with tarfile.open(archive, "r:gz") as tar:
            tar.extractall(directory, filter="data")
        unpacked = directory / f"kasanagi-{version}"
        (directory / "Cargo.toml").write_text(
            f'[workspace]\nmembers = ["{unpacked.name}"]\nresolver = "3"\n', encoding="utf-8")
        shutil.copy2(unpacked / "Cargo.lock", directory)
        prefix = directory / "install"
        run("cargo", "install", "--locked", "--path", str(unpacked),
            "--root", str(prefix), "--target-dir", str(target), cwd=directory)
        binary = "kusanagi.exe" if os.name == "nt" else "kusanagi"
        smoke_command([str(prefix / "bin" / binary)], directory, version)


def registry_version(name, version):
    url = f"{NPM_REGISTRY}/{quote(name, safe='@')}/{quote(version, safe='')}"
    try:
        with urlopen(url, timeout=15) as response:
            return json.load(response)
    except HTTPError as error:
        if error.code == 404:
            return None
        raise


def release_number(version):
    base = version.split("-", 1)[0]
    if not re.fullmatch(r"\d+\.\d+\.\d+", base):
        raise ValueError(f"Expected a major.minor.patch release version, got {version}")
    return tuple(map(int, base.split(".")))


def publish_npm(args):
    packages = [(tar_metadata(path), path) for path in args.archives]
    archives = {manifest["name"]: path for manifest, path in packages}
    expected = {f"{NPM_NAME}-{platform}" for platform in PLATFORMS} if args.stage else {NPM_NAME}
    if set(archives) != expected or len(args.archives) != len(expected):
        raise ValueError(f"Expected exactly {sorted(expected)}, got {sorted(archives)}")
    versions = {manifest["version"] for manifest, _ in packages}
    tag = os.environ["GITHUB_REF_NAME"]
    release = re.fullmatch(r"v([0-9]+\.[0-9]+\.[0-9]+)-[0-9]{6}", tag)
    if release is None:
        raise ValueError(f"Expected a curated tag of the form vMAJOR.MINOR.PATCH-YYMMDD, got {tag}")
    tag_version = release[1]
    if versions != {tag_version}:
        raise ValueError(f"Expected the tag's version {tag_version}, got {sorted(versions)}")
    tag = "kasanagi-candidate" if args.stage else "latest"
    for name, archive in sorted(archives.items()):
        version = tag_version
        digest = base64.b64encode(hashlib.sha512(archive.read_bytes()).digest()).decode("ascii")
        expected_integrity = f"sha512-{digest}"
        existing = registry_version(name, version)
        if existing is None:
            latest = registry_version(name, "latest")
            if latest is None:
                raise ValueError(f"{name} must already exist with a latest version and trusted publishing")
            if not args.stage and (
                release_number(version) < release_number(latest["version"])
                or version == latest["version"]
            ):
                raise ValueError(f"{name}@latest must stay at {latest['version']}")
            run(NPM, "publish", str(archive.resolve()), "--registry", NPM_REGISTRY,
                "--access", "public", "--tag", tag, "--provenance", "--ignore-scripts")
        for _ in range(12):
            existing = registry_version(name, version)
            if existing is not None:
                if existing["dist"]["integrity"] != expected_integrity:
                    raise ValueError(f"{name}@{version} has different bytes on npm")
                latest = registry_version(name, "latest") if not args.stage else None
                if args.stage or (latest is not None and (
                    latest["version"] == version or release_number(latest["version"]) > release_number(version)
                )):
                    print(f"{name}@{version}: verified registry integrity", flush=True)
                    break
            time.sleep(5)
        else:
            raise ValueError(f"{name}@{version} did not appear at the expected npm registry version")


def main():
    parser = argparse.ArgumentParser(description="Build and check Kasanagi release packages")
    actions = parser.add_subparsers(required=True)
    package = actions.add_parser("pack-npm")
    package.add_argument("platform", choices=PLATFORMS)
    package.add_argument("binary", type=Path)
    package.add_argument("out", type=Path)
    package.set_defaults(action=pack)
    desktop = actions.add_parser("pack-desktop")
    desktop.add_argument("platform", choices=PLATFORMS)
    desktop.add_argument("binary", type=Path)
    desktop.add_argument("out", type=Path)
    desktop.add_argument("--mcp-binary", type=Path, required=True)
    desktop.set_defaults(action=pack_desktop)
    npm = actions.add_parser("test-npm")
    npm.add_argument("platform", choices=PLATFORMS)
    npm.add_argument("root", type=Path)
    npm.add_argument("--platform-tar", type=Path)
    npm.set_defaults(action=npm_smoke)
    cargo = actions.add_parser("test-cargo")
    cargo.add_argument("out", type=Path)
    cargo.add_argument("--allow-dirty", action="store_true")
    cargo.set_defaults(action=cargo_smoke)
    publish = actions.add_parser("publish-npm")
    publish.add_argument("archives", type=Path, nargs="+")
    publish.add_argument("--stage", action="store_true")
    publish.set_defaults(action=publish_npm)
    args = parser.parse_args()
    args.action(args)


if __name__ == "__main__":
    main()
