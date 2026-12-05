# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
import hashlib
import json
import os
import random
import subprocess
import tempfile
import threading
import time
from dataclasses import dataclass
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from itertools import pairwise
from pathlib import Path

try:
    from compression import zstd
except ImportError:
    zstd = None

try:
    import zstandard
except ImportError:
    zstandard = None


def decompress_upload(raw):
    if zstd is not None:
        return zstd.decompress(raw)
    with zstandard.ZstdDecompressor().stream_reader(raw) as reader:
        return reader.read()


PROMPT = "Read input.txt, write its uppercase bytes to upper.txt and verify the SHA-256 digest."
SOURCE = (b"Mei file round trip. Verify all bytes.\n" * 2048)[:65536]
CODES = [
    "from pathlib import Path\ndata = Path('input.txt').read_bytes()\nprint(len(data))",
    "print(Path('upper.txt').write_bytes(data.upper()))",
    "from hashlib import sha256\nprint(sha256(Path('upper.txt').read_bytes()).hexdigest())",
]


@dataclass
class Task:
    prompt: str
    codes: list[str]
    results: list[str]
    answer: str
    tokens: list[int]
    files: dict[str, bytes]
    outputs: dict[str, bytes]


def file_task(source):
    size = str(len(source))
    upper = source.upper()
    return Task(
        PROMPT,
        CODES,
        [size, size, hashlib.sha256(upper).hexdigest()],
        "Verified.",
        [43, 34, 44, 11],
        {"input.txt": source},
        {"upper.txt": upper},
    )


def chain_task():
    nodes = list(range(1, 101))
    random.Random(2026).shuffle(nodes)
    nodes.insert(0, 0)
    links = [0] * len(nodes)
    for before, after in pairwise(nodes):
        links[before] = after
    codes = ["import json\nlinks=json.load(open('links.json'))\nprint(links[0])"]
    codes.extend(f"print(links[{node}])" for node in nodes[1:-1])
    return Task(
        "Start at index 0 in links.json. Follow 100 links one at a time and report the final index.",
        codes,
        [str(node) for node in nodes[1:]],
        str(nodes[-1]),
        [42] + [29] * 99 + [11],
        {"links.json": json.dumps(links).encode()},
        {},
    )


def trial(
    executable,
    workspace,
    doctor,
    layout,
    tps,
    idle_ms,
    source=SOURCE,
    *,
    task=None,
    gateway="generic",
    resume=None,
    uplink=0,
):
    explicit_compression = gateway in ("tunnel", "shared")
    if explicit_compression and zstd is None and zstandard is None:
        raise RuntimeError(
            "the compression benchmark needs Python 3.14+ or the zstandard package"
        )
    magpie = gateway == "magpie" or explicit_compression
    task = file_task(source) if task is None else task
    contents = [
        [
            {
                "type": "tool_use",
                "id": f"step-{i}",
                "name": "python",
                "input": {"code": code},
            }
        ]
        for i, code in enumerate(task.codes)
    ] + [[{"type": "text", "text": task.answer}]]
    history = []
    command = [executable, "-p", task.prompt]
    if resume is not None:
        command.extend(["--resume", str(resume.resolve())])
        with resume.open(encoding="utf-8") as trace:
            for line in trace:
                record = json.loads(line)
                if record.get("type") != "mei.obs":
                    history.append({k: record[k] for k in ("role", "content")})
    history.append({"role": "user", "content": task.prompt})
    arrivals, departures, peers, paths = [], [], set(), []
    wire_bytes, json_bytes, upload_ns = [], [], []
    body_digest = hashlib.sha256()
    request_count = 1 + 2 * len(contents)

    class Gateway(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"
        timeout = idle_ms / 1000

        def log_message(self, *_):
            pass

        def reply(self, value, generation=False):
            body = json.dumps(value, separators=(",", ":")).encode()
            status = (
                "HTTP/1.1 200 OK"
                if layout == "implicit"
                else "HTTP/1.0 200 OK\r\nConnection: keep-alive"
            )
            header = f"{status}\r\nContent-Length: {len(body)}\r\n\r\n".encode()
            peers.add(self.client_address)
            paths.append(self.path)
            if layout == "joined":
                body = header + body
            else:
                self.wfile.write(header)
            if generation:
                departures.append(time.perf_counter_ns())
            self.wfile.write(body)

        def do_GET(self):
            if self.path == "/v1/models":
                model = {"id": "fixture"}
                if magpie and gateway != "shared":
                    model["magpie_label"] = "fixture"
                self.reply({"first_id": "fixture", "data": [model]})
            elif magpie and self.path == "/api/hello":
                key = self.headers.get("X-Api-Key")
                if gateway == "shared" and key != "fixture":
                    self.send_error(401, "shared gateway requires its key")
                    return
                if key is not None and (not explicit_compression or key != "fixture"):
                    self.send_error(400, "unexpected credential on gateway probe")
                    return
                self.reply({"name": "magpie", "version": "0.1.4591"})
            elif self.path.startswith("/v1/magpie/route?session=mei-"):
                self.reply({"route": {"model": "fixture", "effort": "high"}})
            else:
                self.send_error(404)

        def do_POST(self):
            length = int(self.headers["Content-Length"])
            reading = time.perf_counter_ns()
            if uplink:
                raw = bytearray()
                start = time.perf_counter()
                while len(raw) < length:
                    block = self.rfile.read(min(65536, length - len(raw)))
                    if not block:
                        raise EOFError("incomplete Messages upload")
                    raw.extend(block)
                    delay = start + len(raw) / uplink - time.perf_counter()
                    if delay > 0:
                        time.sleep(delay)
            else:
                raw = self.rfile.read(length)
            wire_bytes.append(len(raw))
            arrived = time.perf_counter_ns()
            arrivals.append(arrived)
            upload_ns.append(arrived - reading)
            if self.headers.get("Content-Encoding"):
                if not magpie or self.headers["Content-Encoding"] != "zstd":
                    self.send_error(415)
                    return
                raw = decompress_upload(raw)
            json_bytes.append(len(raw))
            body_digest.update(len(raw).to_bytes(8, "big"))
            body_digest.update(raw)
            i = len(arrivals) - 1
            if self.path != "/v1/messages" or i >= len(contents):
                self.send_error(400, "unexpected model request")
                return
            if i:
                result = {
                    "type": "tool_result",
                    "tool_use_id": f"step-{i - 1}",
                    "content": task.results[i - 1] + os.linesep,
                }
                history.append({"role": "user", "content": [result]})
            request = json.loads(raw)
            if (
                request["messages"] != history
                or request["model"] != "fixture"
                or request["output_config"] != {"effort": "high"}
                or not self.headers["X-Magpie-Session"]
            ):
                self.send_error(
                    400, "unexpected model, effort, session or tool history"
                )
                return
            history.append({"role": "assistant", "content": contents[i]})
            time.sleep(task.tokens[i] / tps)
            self.reply(
                {
                    "content": contents[i],
                    "usage": {"output_tokens": task.tokens[i]},
                    "stop_reason": "tool_use" if i < len(task.codes) else "end_turn",
                },
                generation=True,
            )

    with ThreadingHTTPServer(("127.0.0.1", 0), Gateway) as server:
        for name, data in task.files.items():
            (workspace / name).write_bytes(data)
        worker = threading.Thread(
            target=server.serve_forever, kwargs={"poll_interval": 0.01}
        )
        worker.start()
        try:
            env = {
                k: v
                for k, v in os.environ.items()
                if not k.startswith(("HARNESS", "MEI_", "ANTHROPIC_"))
            }
            if explicit_compression:
                env["MEI_GATEWAY_COMPRESSION"] = "1"
            env.update(
                ANTHROPIC_BASE_URL=f"http://127.0.0.1:{server.server_port}",
                ANTHROPIC_API_KEY="fixture",
                MEI_DOCTOR_DIR=str(doctor),
            )
            start = time.perf_counter_ns()
            resumed_bytes = resume.stat().st_size if resume else 0
            wire_budget = (
                (resumed_bytes + 1024 * len(task.codes)) * len(contents) / uplink
                if uplink
                else 0
            )
            job = subprocess.run(
                command,
                check=False,
                cwd=workspace,
                env=env,
                capture_output=True,
                timeout=30
                + sum(task.tokens) / tps
                + request_count * idle_ms / 1000
                + wire_budget,
            )
            wall = time.perf_counter_ns() - start
        finally:
            server.shutdown()
            worker.join()
    if job.returncode:
        raise RuntimeError(job.stderr.decode(errors="replace")[-1200:])
    if job.stdout != task.answer.encode() or any(
        (workspace / name).read_bytes() != data for name, data in task.outputs.items()
    ):
        raise ValueError("incorrect final answer or file")
    records = [json.loads(line) for line in job.stderr.splitlines()]
    if [r["id"] for r in records if r.get("kind") == "tool_start"] != [
        f"step-{i}" for i in range(len(task.codes))
    ]:
        raise ValueError("unexpected tool sequence")
    route = [r for r in records if r.get("kind") == "route"]
    if len(route) != len(contents) or not all(
        r.get("available") and (r["model"], r["effort"]) == ("fixture", "high")
        for r in route
    ):
        raise ValueError("unexpected gateway route")
    if (
        len(paths) - paths.count("/api/hello") != request_count
        or paths.count("/api/hello") > int(magpie)
        or [r["usage"]["output_tokens"] for r in records if r.get("kind") == "usage"]
        != task.tokens
    ):
        raise ValueError("unexpected request or token count")
    return {
        "wall_ns": wall,
        "tokens": sum(task.tokens),
        "post_wire_bytes": sum(wire_bytes),
        "compressed_posts": sum(
            w < j for w, j in zip(wire_bytes, json_bytes, strict=True)
        ),
        "post_json_bytes": sum(json_bytes),
        "request_sha256": body_digest.hexdigest(),
        "upload_ns": upload_ns,
        "tool_ns": [a - d for a, d in zip(arrivals[1:], departures[:-1], strict=True)],
        "requests": len(paths),
        "hello_requests": paths.count("/api/hello"),
        "connections": len(peers),
    }


def main():
    parser = argparse.ArgumentParser(
        description="Compare two release Mei binaries and write one verified trial per JSONL row."
    )
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--rounds", type=int, default=20)
    parser.add_argument(
        "--tps",
        type=int,
        default=100,
        help="o200k_base tokens per second over compact JSON content arrays",
    )
    parser.add_argument(
        "--idle-ms", type=int, default=250, help="gateway keep-alive timeout"
    )
    parser.add_argument(
        "--resume",
        type=Path,
        help="send the same complete Mei JSONL history before both tasks",
    )
    parser.add_argument(
        "--uplink-kib-s",
        type=int,
        default=0,
        help="pace HTTP request reads in KiB/s (0 is unrestricted)",
    )
    parser.add_argument(
        "--gateway",
        choices=("generic", "magpie", "tunnel", "shared"),
        default="generic",
        help="serve a generic gateway, direct Magpie, a loopback tunnel, or a keyed shared Magpie",
    )
    parser.add_argument(
        "--no-warmup", action="store_true", help="measure the first pair too"
    )
    parser.add_argument("--task", choices=("file", "chain"), default="file")
    parser.add_argument(
        "--layout", choices=("split", "joined", "implicit"), action="append"
    )
    args = parser.parse_args()
    task = chain_task() if args.task == "chain" else file_task(SOURCE)
    if args.uplink_kib_s < 0:
        parser.error("uplink cannot be negative")
    if min(args.rounds, args.tps, args.idle_ms) <= 0:
        parser.error("rounds, tps and idle-ms must be positive")
    arms = [
        ("baseline", args.baseline.resolve()),
        ("candidate", args.candidate.resolve()),
    ]
    layouts = args.layout or ["split", "joined", "implicit"]
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for n in range(0 if args.no_warmup else -1, args.rounds):
            start = n % len(layouts)
            for layout in layouts[start:] + layouts[:start]:
                signatures = set()
                for arm, exe in arms if n % 2 == 0 else reversed(arms):
                    with tempfile.TemporaryDirectory(dir=root) as work:
                        result = trial(
                            exe,
                            Path(work),
                            root / arm,
                            layout,
                            args.tps,
                            args.idle_ms,
                            task=task,
                            gateway=args.gateway,
                            resume=args.resume,
                            uplink=args.uplink_kib_s * 1024,
                        )
                    signatures.add(result["request_sha256"])
                    if n >= 0:
                        print(
                            json.dumps(
                                {
                                    "round": n,
                                    "arm": arm,
                                    "layout": layout,
                                    "task": args.task,
                                    "gateway": args.gateway,
                                    "uplink_kib_s": args.uplink_kib_s,
                                    "tps": args.tps,
                                    "idle_ms": args.idle_ms,
                                    **result,
                                }
                            ),
                            flush=True,
                        )
                if len(signatures) != 1:
                    raise ValueError(
                        "the decoded Messages bodies differ between binaries"
                    )


if __name__ == "__main__":
    main()
