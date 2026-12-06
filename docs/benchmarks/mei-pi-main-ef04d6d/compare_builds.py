# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors


import argparse
import csv
import importlib.util
import random
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from time import perf_counter_ns
from types import SimpleNamespace

import run as base

STRESS_RUNNER = Path(__file__).resolve().parent.with_name("mei-pi-main-ef04d6d-stress") / "run.py"
SPEC = importlib.util.spec_from_file_location("stress_fixture", STRESS_RUNNER)
stress = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = stress
SPEC.loader.exec_module(stress)

CELLS = [
    ("short", 1, "auto"),
    ("short", 8, "auto"),
    ("short", 1, "explicit"),
    ("short", 8, "explicit"),
    ("short", 1, "fixed-system"),
    ("resume", 8, "auto"),
    ("tools", 8, "auto"),
    ("tools-200", 8, "auto"),
]
SEED = 271127
ROUNDS = 40
HEADER = ["round", "cohort", "build", "workload", "parallel", "configuration", "attempt",
          "wall_ns", "first_request_ns", "first_catalog_ns", "requests", "tool_round_trip_ns"]


class Fixture(stress.StressFixture):
    def end_headers(self):
        self.send_header("Connection", "keep-alive")
        super().end_headers()

    def do_GET(self):
        if self.path == "/v1/models":
            key = self.headers.get("x-api-key")
            self.server.catalog[key] = perf_counter_ns()
        base.Fixture.do_GET(self)

    def do_POST(self):
        attempt = self.server.attempts.get(self.headers.get("x-api-key"))
        if isinstance(attempt, stress.Attempt):
            stress.StressFixture.do_POST(self)
        else:
            base.Fixture.do_POST(self)


def build_commands(binary, home, url, label):
    root = home / label
    root.mkdir()
    return base.configure(SimpleNamespace(mei=binary, pi=binary), root, url)["Mei"]


def run_batch(server, pool, workspace, command, env, workload, parallel, cohort):
    commands = {"Mei": (command, env)}
    if workload != "tools-200":
        attempts, _, _ = base.batch(server, commands, pool, workspace, "Mei", workload, parallel, cohort)
        for attempt in attempts:
            output_ok = attempt.output == base.ANSWER.encode()
            file_ok = workload != "tools" or (attempt.workspace / "upper.txt").read_bytes() == base.SOURCE.upper()
            if not (attempt.exit_ok and output_ok and file_ok and not attempt.violations
                    and len(attempt.spans) == (4 if workload == "tools" else 1)):
                raise RuntimeError(f"{attempt.key} failed: {attempt.errors.decode(errors='replace')}")
            yield attempt, attempt.spans
        return
    attempts = []
    for index in range(parallel):
        key = f"{cohort}-{index}"
        work = workspace / key
        work.mkdir()
        (work / "input.txt").write_bytes(base.SOURCE)
        attempts.append(stress.Attempt("Mei", 200, work, key))
    server.attempts = {attempt.key: attempt for attempt in attempts}
    gate = threading.Barrier(parallel + 1)
    jobs = [pool.submit(attempt.launch, commands, gate) for attempt in attempts]
    gate.wait()
    for job in jobs:
        job.result()
    for attempt in attempts:
        if not (attempt.exit_ok and attempt.answer_ok and not attempt.violation and attempt.requests == 201):
            raise RuntimeError(f"{attempt.key} failed: {attempt.violation}")
        yield attempt, attempt.timings


def run(args, raw):
    writer = csv.DictWriter(raw, HEADER, lineterminator="\n")
    writer.writeheader()
    rng = random.Random(SEED)
    with (tempfile.TemporaryDirectory(prefix="mei-paired-") as scratch,
          base.ThreadingHTTPServer(("127.0.0.1", 0), Fixture) as server,
          ThreadPoolExecutor(max_workers=8) as pool):
        workspace = Path(scratch)
        url = f"http://127.0.0.1:{server.server_port}"
        commands = {name: build_commands(binary, workspace, url, name)
                    for name, binary in (("release", args.release), ("main", args.main))}
        listener = threading.Thread(target=server.serve_forever, daemon=True)
        listener.start()
        try:
            for number in range(args.rounds + 1):
                order = CELLS.copy()
                rng.shuffle(order)
                with tempfile.TemporaryDirectory(dir=workspace) as directory:
                    for slot, cell in enumerate(order):
                        workload, parallel, configuration = cell
                        names = ("release", "main")
                        if (number + CELLS.index(cell)) % 2:
                            names = names[::-1]
                        for position, name in enumerate(names):
                            command, common = commands[name]
                            env = dict(common)
                            if configuration != "auto":
                                env["HARNESS_MODEL"] = "fixture"
                            if configuration == "fixed-system":
                                env["HARNESS_EXTRA"] = base.compact({"system": "fixture"})
                            cohort = f"r{number:02}-c{slot:02}-a{position}"
                            server.catalog = {}
                            for attempt, spans in run_batch(server, pool, Path(directory), command, env,
                                                            workload, parallel, cohort):
                                catalog = server.catalog.get(attempt.key)
                                if (configuration == "auto") != (catalog is not None):
                                    raise RuntimeError(f"Unexpected model-catalog use in {attempt.key}")
                                if not number:
                                    continue
                                trips = [b[0] - a[1] for a, b in zip(spans, spans[1:])]
                                writer.writerow(dict(round=number, cohort=cohort, build=name,
                                    workload=workload, parallel=parallel, configuration=configuration,
                                    attempt=attempt.key, wall_ns=attempt.end-attempt.start,
                                    first_request_ns=spans[0][0]-attempt.start,
                                    first_catalog_ns=catalog-attempt.start if catalog is not None else "",
                                    requests=len(spans), tool_round_trip_ns="|".join(map(str, trips))))
                raw.flush()
                print(f"Round {number}/{args.rounds} complete", flush=True)
        finally:
            server.shutdown()
            listener.join()


def main():
    parser = argparse.ArgumentParser(description='Interleave the historical and current release builds on the same loopback fixture.')
    parser.add_argument("--release", required=True, type=Path)
    parser.add_argument("--main", required=True, type=Path)
    parser.add_argument("--rounds", type=int, default=ROUNDS)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    args.release = args.release.resolve()
    args.main = args.main.resolve()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    with args.out.open("x", encoding="utf-8", newline="") as raw:
        run(args, raw)


if __name__ == "__main__":
    main()
