# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors


import argparse
import csv
import hashlib
import json
import os
import random
import shlex
import signal
import subprocess
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from contextlib import suppress
from dataclasses import dataclass, field
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from time import perf_counter_ns

SEED = 271127
ROUNDS = 40
DEADLINE = 20
CELLS = [
    (workload, parallel)
    for workload in ("short", "input", "resume", "tools", "memory")
    for parallel in ((1, 8) if workload in ("input", "resume") else (1, 4, 8))
]
SOURCE = (b"Mei file round trip. Verify all bytes.\n" * 2048)[:65536]
HISTORY = [
    ("user" if i % 2 == 0 else "assistant", f"History message {i:02}: " + SOURCE.decode()[:-20])
    for i in range(16)
]
assert sum(len(text.encode()) for _, text in HISTORY) == 1024 * 1024
CODES = [
    "from pathlib import Path\nprint(len(Path('input.txt').read_bytes()))",
    "from pathlib import Path\nprint(Path('upper.txt').write_bytes(Path('input.txt').read_bytes().upper()))",
    "from hashlib import sha256\nfrom pathlib import Path\nprint(sha256(Path('upper.txt').read_bytes()).hexdigest())",
]
EXPECTED = [str(len(SOURCE)), str(len(SOURCE)), hashlib.sha256(SOURCE.upper()).hexdigest()]
ANSWER = "Verified."
HEADER = (
    "schema_version,observation_id,task_attempt_id,request_id,span_start,span_end,"
    "round,build,arm,agent,series,workload,case,cohort,state,sessions,metric,unit,"
    "index,value,failure_class,missing_reason,censored,usage_complete,selected,"
    "in_flight,counter_source,condition"
).split(",")


class BenchmarkServer(ThreadingHTTPServer):
    request_queue_size = 128


def compact(value):
    return json.dumps(value, separators=(",", ":"))


def text_content(content):
    if isinstance(content, str):
        return content
    return "".join(block["text"] for block in content if block["type"] == "text")


def write_session(path, agent, workspace):
    timestamp = "2026-12-06T00:00:00.000Z"
    records = []
    if agent == "Pi":
        records.append(dict(type="session", version=3, id="ef04d6d0-0000-4000-8000-000000000001",
                            timestamp=timestamp, cwd=str(workspace)))
    for i, (role, text) in enumerate(HISTORY):
        message = dict(role=role, content=[dict(type="text", text=text)])
        if agent == "Pi":
            message["timestamp"] = 1796515200000
            if role == "assistant":
                message.update(api="anthropic-messages", provider="fixture", model="fixture",
                               stopReason="stop", usage=dict(input=1, output=1, cacheRead=0,
                               cacheWrite=0, totalTokens=2,
                               cost=dict(input=0, output=0, cacheRead=0, cacheWrite=0, total=0)))
            records.append(dict(type="message", id=f"{i:08x}", parentId=f"{i-1:08x}" if i else None,
                                timestamp=timestamp, message=message))
        else:
            if role == "assistant":
                message["stop_reason"] = "end_turn"
            records.append(message)
    path.write_text("".join(compact(record) + "\n" for record in records), encoding="utf-8")


@dataclass
class Attempt:
    agent: str
    workload: str
    parallel: int
    workspace: Path
    key: str
    prompt: str
    spans: list = field(default_factory=list)
    violations: list = field(default_factory=list)
    ready: threading.Event = field(default_factory=threading.Event)
    release: threading.Event = field(default_factory=threading.Event)
    start: int = 0
    end: int = 0
    process: subprocess.Popen | None = None
    output: bytes = b""
    errors: bytes = b""
    failure: str = "none"
    exit_ok: bool = False

    @property
    def file_task(self):
        return self.workload in ("tools", "memory")

    def check_request(self, request, step):
        messages = request["messages"]
        history = HISTORY if self.workload == "resume" else []
        expected = history + [("user", self.prompt)]
        actual = [(item["role"], text_content(item["content"])) for item in messages[:len(expected)]]
        if request["model"] != "fixture" or actual != expected or len(messages) != len(expected) + 2 * step:
            raise ValueError(f"model, input or history mismatch (got {len(messages)} messages)")
        for i in range(step):
            call, response = messages[len(expected) + 2 * i:len(expected) + 2 * i + 2]
            tool_use = [b for b in call["content"] if b["type"] == "tool_use"]
            results = [b for b in response["content"] if b["type"] == "tool_result"]
            if call["role"] != "assistant" or response["role"] != "user" or tool_use != [self.block(i)]:
                raise ValueError(f"tool invocation {i + 1} mismatch")
            if len(results) != 1 or results[0]["tool_use_id"] != f"toolu_fixture{i}":
                raise ValueError(f"tool result {i + 1} missing or mismatched")
            result = results[0]
            if result.get("is_error") or text_content(result["content"]).strip() != EXPECTED[i]:
                raise ValueError(f"tool result {i + 1} incorrect")

    def block(self, step):
        if not self.file_task or step == len(CODES):
            return dict(type="text", text=ANSWER)
        name = "python" if self.agent == "Mei" else "bash"
        code = CODES[step]
        data = dict(code=code) if name == "python" else dict(command="python3 -c " + shlex.quote(code))
        return dict(type="tool_use", id=f"toolu_fixture{step}", name=name, input=data)

    def run(self, command, env, gate):
        gate.wait()
        self.start = perf_counter_ns()
        try:
            self.process = subprocess.Popen(command, cwd=self.workspace, env=env,
                stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                start_new_session=True)
            self.output, self.errors, self.end, timed_out = communicate_before_deadline(
                self.process, self.start, DEADLINE)
            if timed_out:
                self.failure = "timeout"
            else:
                self.exit_ok = self.process.returncode == 0
        except OSError as error:
            self.end = perf_counter_ns()
            self.failure = "infrastructure"
            self.errors = str(error).encode()


def communicate_before_deadline(process, start, seconds):
    deadline = start + seconds * 1_000_000_000
    try:
        output, errors = process.communicate(timeout=max(0, (deadline - perf_counter_ns()) / 1e9))
    except subprocess.TimeoutExpired:
        end = perf_counter_ns()
        with suppress(ProcessLookupError):
            os.killpg(process.pid, signal.SIGKILL)
        output, errors = process.communicate()
        return output, errors, end, True
    end = perf_counter_ns()
    return output, errors, end, end >= deadline


class Fixture(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    wbufsize = -1

    def log_message(self, *_):
        pass

    def respond(self, status, content_type, body, span=None):
        self.send_response_only(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if span is not None:
            span[1] = perf_counter_ns()
        self.wfile.write(body)
        self.wfile.flush()

    def do_GET(self):
        if self.path == "/v1/models":
            body = compact(dict(first_id="fixture", data=[dict(id="fixture")])).encode()
            self.respond(200, "application/json", body)
        else:
            self.respond(404, "text/plain", b"Unknown fixture endpoint")

    def do_POST(self):
        key = self.headers.get("x-api-key") or self.headers.get("Authorization", "").removeprefix("Bearer ")
        attempt = self.server.attempts.get(key)
        if attempt is None:
            self.respond(403, "text/plain", b"Unknown fixture key")
            return
        raw = self.rfile.read(int(self.headers["Content-Length"]))
        span = [perf_counter_ns(), None]
        step = len(attempt.spans)
        attempt.spans.append(span)
        try:
            if self.path not in ("/v1/messages", "/v1/messages?beta=true") or step >= (4 if attempt.file_task else 1):
                raise ValueError(f"unexpected request {step + 1} at {self.path}")
            attempt.check_request(json.loads(raw), step)
            block = attempt.block(step)
            stop = "tool_use" if block["type"] == "tool_use" else "end_turn"
            if attempt.workload == "memory" and stop == "end_turn":
                attempt.ready.set()
                if not attempt.release.wait(DEADLINE):
                    raise ValueError("memory barrier did not release")
            if attempt.agent == "Mei":
                reply = compact(dict(content=[block], stop_reason=stop, usage=dict(input_tokens=1, output_tokens=1)))
                self.respond(200, "application/json", reply.encode(), span)
            else:
                self.respond(200, "text/event-stream", stream(block, stop), span)
        except (ValueError, TypeError, KeyError) as error:
            attempt.violations.append(str(error))
            self.respond(400, "application/json",
                         compact(dict(type="error", error=dict(type="invalid_request_error", message=str(error)))).encode(),
                         span)


def stream(block, stop):
    is_tool = block["type"] == "tool_use"
    empty_block = {**block, "input": {}} if is_tool else dict(type="text", text="")
    delta = (dict(type="input_json_delta", partial_json=compact(block["input"])) if is_tool
             else dict(type="text_delta", text=block["text"]))
    events = [
        ("message_start", dict(message=dict(id="msg_fixture", type="message", role="assistant",
         model="fixture", content=[], stop_reason=None, usage=dict(input_tokens=1, output_tokens=0)))),
        ("content_block_start", dict(index=0, content_block=empty_block)),
        ("content_block_delta", dict(index=0, delta=delta)),
        ("content_block_stop", dict(index=0)),
        ("message_delta", dict(delta=dict(stop_reason=stop, stop_sequence=None), usage=dict(output_tokens=1))),
        ("message_stop", {}),
    ]
    return "".join(f"event: {name}\ndata: {compact(dict(type=name, **data))}\n\n" for name, data in events).encode()


def tree_pss(attempts):
    children = {}
    for stat in Path("/proc").glob("[0-9]*/stat"):
        try:
            fields = stat.read_text().rsplit(")", 1)[1].split()
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            continue
        children.setdefault(int(fields[1]), []).append(int(stat.parent.name))

    def read_tree(pid):
        lines = Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines()
        own = next(int(line.split()[1]) for line in lines if line.startswith("Pss:"))
        return own + sum(read_tree(child) for child in children.get(pid, ()))

    pids = [attempt.process.pid for attempt in attempts]
    if attempts[0].agent == "Mei" and not all(children.get(pid) for pid in pids):
        raise OSError("a Mei process had no Python guest at the barrier")
    return sum(read_tree(pid) for pid in pids)


def configure(args, home, url):
    pi = home / "pi"
    pi.mkdir()
    models = dict(providers=dict(fixture=dict(baseUrl=url, api="anthropic-messages", apiKey="fixture",
        models=[dict(id="fixture", reasoning=False, contextWindow=200000, maxTokens=8192)])))
    (pi / "models.json").write_text(compact(models), encoding="utf-8")
    settings = dict(compaction=dict(enabled=False), retry=dict(enabled=False),
                    cacheWarming=dict(enabled=False))
    (pi / "settings.json").write_text(compact(settings), encoding="utf-8")
    env = dict(HOME=str(home), PATH=os.environ["PATH"], LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1",
               TMPDIR=str(home), PI_CODING_AGENT_DIR=str(pi), MEI_DOCTOR_DIR=str(home / "doctor"),
               MEI_DOCTOR_TOOLCHAINS="off", MEI_GATEWAY_COMPRESSION="0", ANTHROPIC_BASE_URL=url)
    return {
        "Mei": ([str(args.mei)], env),
        "Pi": ([str(args.pi), "--offline", "--no-extensions", "--no-mcp", "--no-skills",
                "--no-prompt-templates", "--no-themes", "--no-context-files",
                "--provider", "fixture", "--model", "fixture", "--tools", "bash"], env),
    }


def prepare(attempt, commands):
    workspace = attempt.workspace
    workspace.mkdir()
    if attempt.file_task:
        (workspace / "input.txt").write_bytes(SOURCE)
    command, common = commands[attempt.agent]
    command = [*command]
    env = dict(common)
    if attempt.agent == "Mei":
        env["ANTHROPIC_API_KEY"] = attempt.key
    else:
        command += ["--api-key", attempt.key]
    if attempt.workload == "resume":
        session = workspace / "history.jsonl"
        write_session(session, attempt.agent, workspace)
        command += ["--resume" if attempt.agent == "Mei" else "--session", str(session)]
    elif attempt.agent == "Pi":
        command += ["--no-session"]
    return [*command, "-p", attempt.prompt], env


def batch(server, commands, pool, directory, agent, workload, parallel, cohort):
    prompt = {
        "input": "Read this text and reply Verified.\n" + SOURCE.decode(),
        "resume": "Read the resumed history and reply Verified.",
        "short": "Reply Verified.",
        "tools": "Read input.txt, write its uppercase bytes to upper.txt and verify the SHA-256 digest.",
    }["tools" if workload == "memory" else workload]
    attempts = [Attempt(agent, workload, parallel, directory / f"{cohort}-{i}", f"{cohort}-{i}", prompt)
                for i in range(parallel)]
    jobs = [prepare(attempt, commands) for attempt in attempts]
    server.attempts = {attempt.key: attempt for attempt in attempts}
    gate = threading.Barrier(parallel + 1)
    futures = [pool.submit(attempt.run, *job, gate) for attempt, job in zip(attempts, jobs, strict=True)]
    pss = None
    memory_error = ""
    gate.wait()
    if workload == "memory":
        try:
            memory_deadline = perf_counter_ns() + DEADLINE * 1_000_000_000
            if all(attempt.ready.wait(max(0, (memory_deadline - perf_counter_ns()) / 1e9)) for attempt in attempts):
                pss = tree_pss(attempts)
            else:
                memory_error = "Some clients did not reach the final-response barrier"
        except (OSError, StopIteration) as error:
            memory_error = f"PSS sampling failed: {error}"
        finally:
            for attempt in attempts:
                attempt.release.set()
    for future in futures:
        future.result()
    return attempts, pss, memory_error


def observations(attempts, pss, memory_error, number, cohort, build):
    first = attempts[0]
    shared = dict(schema_version=1, round=f"r{number:02}", build=build, arm="observed",
                  agent=first.agent, workload=first.workload, case=f"parallel-{first.parallel}",
                  cohort=cohort, selected=1, censored=0, usage_complete=0, failure_class="none",
                  counter_source="CLOCK_MONOTONIC",
                  condition="persistent Python" if first.agent == "Mei" else "Bash launches Python")

    def row(series, metric, unit, value, index, **fields):
        return dict(shared, series=series, metric=metric, unit=unit, index=index, value=value) | fields

    verified = True
    for i, attempt in enumerate(attempts):
        index = i * 8
        functional = attempt.output.strip() == ANSWER.encode()
        if attempt.file_task:
            upper = attempt.workspace / "upper.txt"
            functional = functional and upper.is_file() and upper.read_bytes() == SOURCE.upper()
        contract = len(attempt.spans) == (4 if attempt.file_task else 1) and not attempt.violations
        failure = attempt.failure
        if failure == "none" and not (functional and contract and attempt.exit_ok):
            failure = "capability"
        if failure != "none":
            verified = False
            print(f"{attempt.key} {attempt.workload} {failure} {attempt.violations}: "
                  f"{attempt.errors.decode(errors='replace')[-900:]}", flush=True)
        fields = dict(task_attempt_id=attempt.key, failure_class=failure)
        for metric, value in (("normal_completion", attempt.exit_ok), ("functional", functional),
                              ("contract", contract)):
            missing = "Process could not start" if failure == "infrastructure" else ""
            yield row("task_outcomes", metric, "ratio", int(value), index,
                      **fields, missing_reason=missing)
        if first.workload == "memory":
            continue
        wall = attempt.end - attempt.start
        yield row("task_wall", "wall", "ns", wall, index, **fields, span_start=0,
                  span_end=wall / 1e9, censored=int(failure == "timeout"),
                  missing_reason="" if failure in ("none", "timeout") else failure)
        spans = [(start - attempt.start, end - attempt.start) for start, end in attempt.spans
                 if end is not None and attempt.start <= start <= end <= attempt.end]
        missing = "" if failure == "none" else failure
        yield row("task_requests", "requests", "requests", len(attempt.spans), index,
                  **fields, missing_reason=missing)
        if spans:
            yield row("startup", "launch_to_request", "ns", spans[0][0], index,
                      **fields, missing_reason=missing)
        if failure != "none":
            continue
        for j, (start, end) in enumerate(spans):
            yield row("request_latency", "model_latency", "ns", end - start, index + j,
                      **fields, span_start=start / 1e9, span_end=end / 1e9, request_id=f"model-{j}")
            if j:
                begin = spans[j - 1][1]
                yield row("local_tool", "tool_latency", "ns", start - begin, index + j,
                          **fields, span_start=begin / 1e9, span_end=start / 1e9, request_id=f"tool-{j}",
                          state="first" if j == 1 else "later")
    if first.workload == "memory":
        missing = memory_error or ("" if verified else "Batch did not pass the fixture")
        yield row("session_memory", "tree_pss", "MiB", pss / 1024 if pss is not None else 0, 0,
                  sessions=first.parallel, state="active", in_flight=first.parallel if pss is not None else "",
                  counter_source="/proc/PID/smaps_rollup", missing_reason=missing,
                  failure_class="infrastructure" if memory_error else ("none" if verified else "capability"))
    else:
        wall = max(attempt.end for attempt in attempts) - min(attempt.start for attempt in attempts)
        yield row("task_wall", "batch_wall", "ns", wall, 0, missing_reason="" if verified else "Batch did not pass the fixture")
        yield row("task_wall", "batch_tasks_per_second", "ratio", first.parallel * 1e9 / wall, 0,
                  missing_reason="" if verified else "Batch did not pass the fixture")


def main():
    parser = argparse.ArgumentParser(description='Measure fresh Mei and Pi processes against one loopback Messages fixture.')
    parser.add_argument("--mei", required=True, type=lambda value: Path(os.path.abspath(value)))
    parser.add_argument("--pi", required=True, type=lambda value: Path(os.path.abspath(value)))
    parser.add_argument("--revision", required=True)
    parser.add_argument("--pi-version", required=True)
    parser.add_argument("--rounds", type=int, default=ROUNDS)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    builds = {"Mei": args.revision, "Pi": args.pi_version}
    rng = random.Random(SEED)
    ordinal = 0
    with (tempfile.TemporaryDirectory(prefix="mei-pi-") as scratch,
          BenchmarkServer(("127.0.0.1", 0), Fixture) as server,
          ThreadPoolExecutor(max_workers=max(parallel for _, parallel in CELLS)) as pool,
          args.out.open("x", encoding="utf-8", newline="") as output):
        home = Path(scratch)
        commands = configure(args, home, f"http://127.0.0.1:{server.server_port}")
        listener = threading.Thread(target=server.serve_forever, daemon=True)
        listener.start()
        writer = csv.DictWriter(output, HEADER, lineterminator="\n")
        writer.writeheader()
        try:
            for number in range(args.rounds + 1):
                order = CELLS.copy()
                rng.shuffle(order)
                with tempfile.TemporaryDirectory(dir=home, prefix="round-") as directory:
                    for slot, (workload, parallel) in enumerate(order):
                        agents = ("Mei", "Pi") if (number + CELLS.index((workload, parallel))) % 2 == 0 else ("Pi", "Mei")
                        for position, agent in enumerate(agents):
                            cohort = f"r{number:02}-c{slot:02}-a{position}"
                            result = batch(server, commands, pool, Path(directory), agent, workload, parallel, cohort)
                            for record in observations(*result, number, cohort, builds[agent]):
                                if number:
                                    ordinal += 1
                                    writer.writerow(dict(record, observation_id=f"o{ordinal:06}"))
                                elif record.get("failure_class") != "none" or record.get("missing_reason"):
                                    raise RuntimeError(f"Warm-up failed in {agent}/{workload}/{parallel}: {record}")
                output.flush()
                print(f"Round {number}/{args.rounds} complete", flush=True)
        finally:
            server.shutdown()
            listener.join()


if __name__ == "__main__":
    main()
