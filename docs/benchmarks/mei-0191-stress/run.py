# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors


import argparse
import csv
import gzip
import io
import json
import os
import random
import shlex
import subprocess
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path
from time import perf_counter_ns

FIXTURE_DIR = Path(__file__).resolve().parent.parent / "mei-0191"
sys.path.insert(0, str(FIXTURE_DIR))
from run import (ANSWER, HEADER, SOURCE, BenchmarkServer, Fixture,
                 compact, communicate_before_deadline, configure, stream, text_content)

SEED = 271127
ROUNDS = 40
DEADLINE = 180
CELLS = [(calls, parallel) for calls in (50, 100, 200) for parallel in (1, 4, 8)]
EVENTS = ["task_attempt_id", "call", "response_start_ns", "next_request_ns"]


@dataclass
class Attempt:
    agent: str
    calls: int
    workspace: Path
    key: str
    start: int = 0
    end: int = 0
    failure: str = "none"
    exit_ok: bool = False
    answer_ok: bool | None = None
    answer_error: str = ""
    requests: int = 0
    violation: str = ""
    timings: list = field(default_factory=list)

    @property
    def prompt(self):
        return (f"Perform {self.calls} serial reads from input.txt as instructed by the tool calls. "
                f"After verifying the last value, reply {ANSWER}")

    def block(self, step):
        if step == self.calls:
            return dict(type="text", text=ANSWER)
        code = f"from pathlib import Path\nprint(Path('input.txt').read_bytes()[{step}] + {step})"
        name = "python" if self.agent == "Mei" else "bash"
        tool_input = dict(code=code) if name == "python" else dict(command="python3 -c " + shlex.quote(code))
        return dict(type="tool_use", id=f"toolu_fixture{step}", name=name, input=tool_input)

    def verify(self, request, step):
        messages = request["messages"]
        if request["model"] != "fixture" or len(messages) != 2 * step + 1:
            raise ValueError(f"unexpected model or message count at step {step}")
        if messages[0]["role"] != "user" or text_content(messages[0]["content"]) != self.prompt:
            raise ValueError("opening prompt changed")
        checks = range(step) if step == self.calls else range(max(0, step - 1), step)
        for i in checks:
            invocation, response = messages[2 * i + 1:2 * i + 3]
            calls = [part for part in invocation["content"] if part["type"] == "tool_use"]
            results = [part for part in response["content"] if part["type"] == "tool_result"]
            if invocation["role"] != "assistant" or response["role"] != "user" or calls != [self.block(i)]:
                raise ValueError(f"tool call {i + 1} changed")
            if len(results) != 1 or results[0]["tool_use_id"] != f"toolu_fixture{i}":
                raise ValueError(f"tool result {i + 1} missing")
            if results[0].get("is_error") or text_content(results[0]["content"]).strip() != str(SOURCE[i] + i):
                raise ValueError(f"tool result {i + 1} incorrect")

    def launch(self, commands, gate):
        command, common = commands[self.agent]
        env = dict(common)
        if self.agent == "Mei":
            env["ANTHROPIC_API_KEY"] = self.key
        else:
            command = [*command, "--api-key", self.key, "--no-session"]
        command = [*command, "-p", self.prompt]
        gate.wait()
        self.start = perf_counter_ns()
        try:
            process = subprocess.Popen(command, cwd=self.workspace, env=env, start_new_session=True,
                stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        except OSError as error:
            self.end = perf_counter_ns()
            self.failure = "infrastructure"
            self.violation = str(error)
            return
        output, errors, self.end, timed_out = communicate_before_deadline(process, self.start, DEADLINE)
        if timed_out:
            self.failure = "timeout"
            return
        self.exit_ok = process.returncode == 0
        self.answer_ok = False
        if output.strip() == ANSWER.encode():
            try:
                self.answer_ok = (self.workspace / "input.txt").read_bytes() == SOURCE
            except OSError as error:
                self.answer_error = f"Read input after task: {error}"
            else:
                if not self.answer_ok:
                    self.answer_error = "Input file changed"
        else:
            self.answer_error = "Unexpected final answer"
        if not self.exit_ok:
            self.violation = self.violation or errors.decode(errors="replace")[-500:]


class StressFixture(Fixture):
    def do_POST(self):
        key = self.headers.get("x-api-key") or self.headers.get("Authorization", "").removeprefix("Bearer ")
        attempt = self.server.attempts.get(key)
        if attempt is None:
            self.respond(403, "text/plain", b"Unknown fixture key")
            return
        body = self.rfile.read(int(self.headers["Content-Length"]))
        timing = [perf_counter_ns(), None]
        step = attempt.requests
        attempt.requests += 1
        attempt.timings.append(timing)
        try:
            if self.path not in ("/v1/messages", "/v1/messages?beta=true") or step > attempt.calls:
                raise ValueError(f"unexpected request {step + 1} at {self.path}")
            attempt.verify(json.loads(body), step)
            block = attempt.block(step)
            stop = "tool_use" if step < attempt.calls else "end_turn"
            if attempt.agent == "Mei":
                reply = compact(dict(content=[block], stop_reason=stop, usage=dict(input_tokens=1, output_tokens=1)))
                self.respond(200, "application/json", reply.encode(), timing)
            else:
                self.respond(200, "text/event-stream", stream(block, stop), timing)
        except (ValueError, TypeError, KeyError, OSError) as error:
            attempt.violation = str(error)
            self.close_connection = True
            if timing[1] is None:
                self.respond(400, "application/json",
                             compact(dict(type="error", error=dict(type="invalid_request_error", message=str(error)))).encode(),
                             timing)


def batches(server, pool, commands, directory, rng, number):
    order = CELLS.copy()
    rng.shuffle(order)
    for slot, (calls, parallel) in enumerate(order):
        first = (number + CELLS.index((calls, parallel))) % 2
        agents = ("Mei", "Pi") if first == 0 else ("Pi", "Mei")
        for position, agent in enumerate(agents):
            cohort = f"r{number:02}-c{slot:02}-a{position}"
            attempts = []
            for index in range(parallel):
                key = f"{cohort}-{index}"
                workspace = directory / key
                workspace.mkdir()
                (workspace / "input.txt").write_bytes(SOURCE)
                attempts.append(Attempt(agent, calls, workspace, key))
            server.attempts = {attempt.key: attempt for attempt in attempts}
            gate = threading.Barrier(parallel + 1)
            jobs = [pool.submit(attempt.launch, commands, gate) for attempt in attempts]
            gate.wait()
            for job in jobs:
                job.result()
            yield calls, parallel, cohort, attempts


def collect(args, handler, rows, events, directory):
    build = {"Mei": args.revision, "Pi": args.pi_version}
    rng = random.Random(SEED)
    ordinal = 0
    with (BenchmarkServer(("127.0.0.1", 0), handler) as server,
          ThreadPoolExecutor(max_workers=8) as pool):
        commands = configure(args, directory, f"http://127.0.0.1:{server.server_port}")
        listener = threading.Thread(target=server.serve_forever, daemon=True)
        listener.start()
        try:
            for number in range(args.rounds + 1):
                with tempfile.TemporaryDirectory(dir=directory) as scratch:
                    for calls, parallel, cohort, attempts in batches(server, pool, commands, Path(scratch), rng, number):
                        for index, attempt in enumerate(attempts):
                            contract = attempt.requests == calls + 1 and not attempt.violation
                            flags = attempt.exit_ok, attempt.answer_ok, contract
                            failure = attempt.failure
                            if failure == "none" and not all(flags):
                                failure = "capability"
                            if failure != "none":
                                print(f"{attempt.key} {attempt.agent} {calls}/{parallel} {failure}: {attempt.violation or attempt.answer_error}", flush=True)
                                if number == 0:
                                    raise RuntimeError("Stress matrix warm-up failed")
                            if number == 0:
                                continue
                            common = dict(schema_version=1, task_attempt_id=attempt.key, round=f"r{number:02}",
                                          build=build[attempt.agent], arm="observed", agent=attempt.agent,
                                          workload=f"tools-{calls}", case=f"parallel-{parallel}", cohort=cohort,
                                          index=index, failure_class=failure, censored=0, usage_complete=0,
                                          selected=1, counter_source="CLOCK_MONOTONIC",
                                          condition="persistent Python" if attempt.agent == "Mei" else "Bash launches Python")
                            wall = attempt.end - attempt.start
                            measurements = [
                                dict(series="task_wall", metric="wall", unit="ns", value=wall,
                                     span_start=0, span_end=wall / 1e9, censored=int(failure == "timeout"),
                                     missing_reason="" if failure in ("none", "timeout") else failure),
                                dict(series="task_requests", metric="requests", unit="requests",
                                     value=attempt.requests, missing_reason="" if failure == "none" else failure),
                            ]
                            for flag, metric in zip(flags, ("normal_completion", "functional", "contract"), strict=True):
                                missing = ""
                                if failure == "infrastructure":
                                    missing = "Process could not start"
                                elif flag is None:
                                    missing = "Deadline reached before the functional check"
                                measurements.append(dict(series="task_outcomes", metric=metric, unit="ratio",
                                                         value=int(bool(flag)), missing_reason=missing))
                            for measurement in measurements:
                                ordinal += 1
                                rows.writerow(common | measurement | dict(observation_id=f"s{ordinal:06}"))
                            for call, (previous, following) in enumerate(zip(attempt.timings, attempt.timings[1:]), 1):
                                end, start = previous[1], following[0]
                                if end is not None and attempt.start <= end <= start <= attempt.end:
                                    events.writerow((attempt.key, call, end - attempt.start, start - attempt.start))
                        print(f"Round {number}/{args.rounds} {calls} calls × {parallel}: {attempts[0].agent} complete", flush=True)
                print(f"Round {number}/{args.rounds} complete", flush=True)
        finally:
            server.shutdown()
            listener.join()


def main():
    parser = argparse.ArgumentParser(description='Run the Mei/Pi serial-tool workloads with 50, 100 and 200 calls per task.')
    parser.add_argument("--mei", required=True, type=lambda value: Path(os.path.abspath(value)))
    parser.add_argument("--pi", required=True, type=lambda value: Path(os.path.abspath(value)))
    parser.add_argument("--revision", required=True)
    parser.add_argument("--pi-version", required=True)
    parser.add_argument("--rounds", type=int, default=ROUNDS)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    args.out.mkdir(exist_ok=True, parents=True)
    with (tempfile.TemporaryDirectory(prefix="mei-pi-stress-") as scratch,
          (args.out / "results.csv").open("x", encoding="utf-8", newline="", buffering=1) as output,
          (args.out / "tool-round-trips.csv.gz").open("xb") as raw,
          gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as compressed,
          io.TextIOWrapper(compressed, encoding="utf-8", newline="") as trace):
        rows = csv.DictWriter(output, HEADER, lineterminator="\n")
        events = csv.writer(trace, lineterminator="\n")
        rows.writeheader()
        events.writerow(EVENTS)
        collect(args, StressFixture, rows, events, Path(scratch))


if __name__ == "__main__":
    main()
