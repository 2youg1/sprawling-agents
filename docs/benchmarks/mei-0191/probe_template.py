# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors


import argparse
import csv
import hashlib
import re
import shutil
import subprocess
import tempfile
import threading
from pathlib import Path

import compare_builds as comparison
import run as fixture


class Probe(fixture.Attempt):
    def check_request(self, request, step):
        super().check_request(request, step)
        self.system_sha256 = hashlib.sha256(request["system"].encode()).hexdigest()


def version(name, env):
    path = shutil.which(name, path=env["PATH"])
    if path is None:
        return "unavailable"
    probe_env = dict(env, RUSTUP_AUTO_INSTALL="0", COREPACK_ENABLE_NETWORK="0")
    try:
        result = subprocess.run([path, "--version"], env=probe_env, timeout=3,
                                capture_output=True, check=True)
        first_line = result.stdout.split(b"\n", 1)[0].decode()
    except (OSError, subprocess.SubprocessError, UnicodeDecodeError):
        return "unavailable"
    return next((word for word in first_line.split()
                 if re.fullmatch(r"[0-9][a-zA-Z0-9.+-]*\.[a-zA-Z0-9.+-]*", word)),
                "unavailable")


def measure(server, root, commands, env, template, name):
    with tempfile.TemporaryDirectory(dir=root) as temporary:
        attempt = Probe("Mei", "short", 1, Path(temporary) / "work", name, "Reply Verified.")
        server.attempts = {name: attempt}
        command, task_env = fixture.prepare(attempt, {"Mei": (commands, dict(env, MEI_SYSTEM_PROMPT=str(template)))})
        attempt.run(command, task_env, threading.Barrier(1))
        if not (attempt.exit_ok and not attempt.violations and attempt.output == fixture.ANSWER.encode()
                and len(attempt.spans) == 1):
            raise RuntimeError(attempt.errors.decode(errors="replace"))
        return attempt.spans[0][0] - attempt.start, attempt.system_sha256


def main():
    parser = argparse.ArgumentParser(description='Compare runtime version placeholders with byte-identical literal system text.')
    parser.add_argument("--mei", required=True, type=Path)
    parser.add_argument("--template", default=Path("Mei/src/MEI.md"), type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--trace-dir", type=Path)
    args = parser.parse_args()
    with (tempfile.TemporaryDirectory(prefix="mei-prompt-probe-") as scratch,
          fixture.BenchmarkServer(("127.0.0.1", 0), comparison.Fixture) as server,
          args.out.open("x", encoding="utf-8", newline="") as output):
        home = Path(scratch)
        binary, env = comparison.build_commands(args.mei.resolve(), home,
            f"http://127.0.0.1:{server.server_port}", "main")
        env["HARNESS_MODEL"] = "fixture"
        source = args.template.read_text(encoding="utf-8")
        reference, literal = home / "slots.md", home / "literals.md"
        reference.write_text(source, encoding="utf-8")
        for program in ("uv", "bun", "cargo"):
            source = source.replace("{{version:" + program + "}}", version(program, env))
        literal.write_text(source, encoding="utf-8")
        writer = csv.writer(output, lineterminator="\n")
        writer.writerow(("round", "mode", "launch_to_request_ns", "system_sha256"))
        listener = threading.Thread(target=server.serve_forever, daemon=True)
        listener.start()
        try:
            hashes = set()
            for number in range(41):
                cases = [("version-slots", reference), ("version-literals", literal)]
                if number % 2:
                    cases.reverse()
                for name, template in cases:
                    duration, digest = measure(server, home, binary, env, template, name)
                    if number:
                        writer.writerow((number, name, duration, digest))
                    hashes.add(digest)
            if len(hashes) != 1:
                raise ValueError("The fixture received different system prompt bytes")
            if args.trace_dir:
                args.trace_dir.mkdir(parents=True, exist_ok=True)
                for name, template in cases:
                    trace = args.trace_dir.resolve() / f"{name}.strace"
                    command = ["strace", "-f", "-ttt", "-T", "-o", str(trace),
                               "-e", "trace=execve,waitid,wait4,connect,pidfd_open,poll,ppoll", *binary]
                    measure(server, home, command, env, template, name)
        finally:
            server.shutdown()
            listener.join()


if __name__ == "__main__":
    main()
