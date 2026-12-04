# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
import hashlib
import json
import os
import subprocess
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

PROMPT = "Read input.txt, write its uppercase bytes to upper.txt and verify the SHA-256 digest."
SOURCE = (b"Mei file round trip. Verify all bytes.\n" * 2048)[:65536]
CODES = [
    "from pathlib import Path\ndata = Path('input.txt').read_bytes()\nprint(len(data))",
    "print(Path('upper.txt').write_bytes(data.upper()))",
    "from hashlib import sha256\nprint(sha256(Path('upper.txt').read_bytes()).hexdigest())",
]
CONTENTS = [
    [{"type": "tool_use", "id": f"step-{i}", "name": "python", "input": {"code": code}}]
    for i, code in enumerate(CODES)
] + [[{"type": "text", "text": "Verified."}]]
OUTPUT_TOKENS = [43, 34, 44, 11]


def trial(executable, workspace, doctor, layout, tps, idle_ms, source=SOURCE):
    expected = [
        str(len(source)),
        str(len(source)),
        hashlib.sha256(source.upper()).hexdigest(),
    ]
    history = [{"role": "user", "content": PROMPT}]
    arrivals, departures, peers, paths = [], [], set(), []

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
                self.reply({"first_id": "fixture", "data": [{"id": "fixture"}]})
            elif self.path.startswith("/v1/magpie/route?session=mei-"):
                self.reply({"route": {"model": "fixture", "effort": "high"}})
            else:
                self.send_error(404)

        def do_POST(self):
            raw = self.rfile.read(int(self.headers["Content-Length"]))
            arrivals.append(time.perf_counter_ns())
            i = len(arrivals) - 1
            if self.path != "/v1/messages" or i >= len(CONTENTS):
                self.send_error(400, "unexpected model request")
                return
            if i:
                result = {
                    "type": "tool_result",
                    "tool_use_id": f"step-{i - 1}",
                    "content": expected[i - 1] + os.linesep,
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
            history.append({"role": "assistant", "content": CONTENTS[i]})
            time.sleep(OUTPUT_TOKENS[i] / tps)
            self.reply(
                {
                    "content": CONTENTS[i],
                    "usage": {"output_tokens": OUTPUT_TOKENS[i]},
                    "stop_reason": "tool_use" if i < len(CODES) else "end_turn",
                },
                generation=True,
            )

    with ThreadingHTTPServer(("127.0.0.1", 0), Gateway) as server:
        (workspace / "input.txt").write_bytes(source)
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
            env.update(
                ANTHROPIC_BASE_URL=f"http://127.0.0.1:{server.server_port}",
                ANTHROPIC_API_KEY="fixture",
                MEI_DOCTOR_DIR=str(doctor),
            )
            start = time.perf_counter_ns()
            job = subprocess.run(
                [executable, "-p", PROMPT],
                check=False,
                cwd=workspace,
                env=env,
                capture_output=True,
                timeout=30 + sum(OUTPUT_TOKENS) / tps + 9 * idle_ms / 1000,
            )
            wall = time.perf_counter_ns() - start
        finally:
            server.shutdown()
            worker.join()
    if job.returncode:
        raise RuntimeError(job.stderr.decode(errors="replace")[-1200:])
    if (
        job.stdout != b"Verified."
        or (workspace / "upper.txt").read_bytes() != source.upper()
    ):
        raise ValueError("incorrect final answer or file")
    records = [json.loads(line) for line in job.stderr.splitlines()]
    if [r["id"] for r in records if r.get("kind") == "tool_start"] != [
        f"step-{i}" for i in range(3)
    ]:
        raise ValueError("unexpected tool sequence")
    route = [r for r in records if r.get("kind") == "route"]
    if len(route) != 4 or not all(
        r.get("available") and (r["model"], r["effort"]) == ("fixture", "high")
        for r in route
    ):
        raise ValueError("unexpected gateway route")
    if (
        len(paths) != 9
        or [r["usage"]["output_tokens"] for r in records if r.get("kind") == "usage"]
        != OUTPUT_TOKENS
    ):
        raise ValueError("unexpected request or token count")
    return {
        "wall_ns": wall,
        "tool_ns": [a - d for a, d in zip(arrivals[1:], departures[:-1], strict=True)],
        "requests": len(paths),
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
    args = parser.parse_args()
    if min(args.rounds, args.tps, args.idle_ms) <= 0:
        parser.error("rounds, tps and idle-ms must be positive")
    arms = [
        ("baseline", args.baseline.resolve()),
        ("candidate", args.candidate.resolve()),
    ]
    layouts = ["split", "joined", "implicit"]
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for n in range(-1, args.rounds):
            start = n % len(layouts)
            for layout in layouts[start:] + layouts[:start]:
                for arm, exe in arms if n % 2 == 0 else reversed(arms):
                    with tempfile.TemporaryDirectory(dir=root) as work:
                        result = trial(
                            exe, Path(work), root / arm, layout, args.tps, args.idle_ms
                        )
                    if n >= 0:
                        print(
                            json.dumps(
                                {
                                    "round": n,
                                    "arm": arm,
                                    "layout": layout,
                                    "tps": args.tps,
                                    "idle_ms": args.idle_ms,
                                    **result,
                                }
                            ),
                            flush=True,
                        )


if __name__ == "__main__":
    main()
