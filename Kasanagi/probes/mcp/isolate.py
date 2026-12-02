# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import threading


class LocalFixture(BaseHTTPRequestHandler):
    def do_POST(self):
        request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        expected = [{"role": "user", "content": "Review only this paragraph:\nShip the reviewed narrow change."}]
        allowed = (self.path == "/v1/messages" and request.get("model") == "fixture/review"
                   and request.get("messages") == expected)
        if not allowed:
            self.send_error(400)
            return
        body = json.dumps({"stop_reason": "end_turn", "content": "Ship only the reviewed change."}).encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
        self.server.count += 1

    def log_message(self, *_args):
        pass


def inside(port, marker):
    if marker.exists():
        raise ValueError("The isolated worker can see a file outside its approved mounts")
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=1):
            raise ValueError("The isolated worker can connect to an unapproved host listener")
    except OSError:
        pass
    if not Path("/tools/mei").exists():
        subprocess.run(["/tools/probe", "/tools/kusanagi"], check=True, timeout=20)
        return
    with HTTPServer(("127.0.0.1", 0), LocalFixture) as model:
        model.count = 0
        loop = threading.Thread(target=model.serve_forever)
        loop.start()
        env = dict(os.environ, KASANAGI_PROBE_MEI_ROUTE=f"127.0.0.1:{model.server_port}")
        try:
            subprocess.run(["/tools/probe", "/tools/kusanagi"], check=True, timeout=20, env=env)
        finally:
            model.shutdown()
            loop.join()
        if model.count != 1:
            raise ValueError(f"Expected one reviewed request to the isolated fixture, saw {model.count}")
        print("Mei sent only the approved paragraph to the isolated Messages fixture")


def outside(probe, kusanagi, mei, uv):
    with tempfile.TemporaryDirectory() as temporary, socket.socket() as unapproved:
        marker = Path(temporary) / "outside.txt"
        marker.write_text("host-only fixture", encoding="utf-8")
        unapproved.bind(("127.0.0.1", 0))
        unapproved.listen()
        unapproved.setblocking(False)
        port = str(unapproved.getsockname()[1])
        library_paths = [str(path) for path in (Path("/usr"), Path("/lib"), Path("/lib64")) if path.exists()]
        system_mounts = [argument for path in library_paths for argument in ("--ro-bind", path, path)]
        script = Path(__file__).resolve()
        worker = []
        if mei is not None:
            if uv is None:
                raise ValueError("Supply the existing uv binary with --uv when testing Mei")
            worker = ["--ro-bind", str(mei.resolve()), "/tools/mei", "--ro-bind", str(uv.resolve()), "/tools/uv"]
        command = ["bwrap", "--unshare-user", "--unshare-net", "--unshare-pid", "--unshare-ipc",
                   "--die-with-parent", "--clearenv", *system_mounts, "--proc", "/proc", "--dev", "/dev",
                   "--tmpfs", "/tmp", "--dir", "/work", "--chdir", "/work", "--dir", "/tools",
                   "--setenv", "XDG_STATE_HOME", "/tmp/state", "--ro-bind", str(probe.resolve()), "/tools/probe",
                   "--ro-bind", str(kusanagi.resolve()), "/tools/kusanagi", "--ro-bind", str(script),
                   "/tools/isolate.py", *worker, "/usr/bin/python3", "/tools/isolate.py", "inside", port, str(marker)]
        subprocess.run(command, check=True, timeout=30)
        try:
            unexpected, _ = unapproved.accept()
        except BlockingIOError:
            print("isolated local Project task could not reach the unapproved listener or host file")
        else:
            unexpected.close()
            raise ValueError("The unapproved host listener received a connection")


def main():
    parser = argparse.ArgumentParser(description="Verify the scoped Sprawling MCP lane in Linux namespaces")
    sub = parser.add_subparsers(dest="mode", required=True)
    local = sub.add_parser("outside")
    local.add_argument("probe", type=Path)
    local.add_argument("kusanagi", type=Path)
    local.add_argument("--mei", type=Path)
    local.add_argument("--uv", type=Path)
    isolated = sub.add_parser("inside")
    isolated.add_argument("port", type=int)
    isolated.add_argument("marker", type=Path)
    production = sub.add_parser("production")
    production.add_argument("probe", type=Path)
    production.add_argument("kusanagi", type=Path)
    args = parser.parse_args()
    if args.mode == "outside":
        outside(args.probe, args.kusanagi, args.mei, args.uv)
    elif args.mode == "production":
        with tempfile.TemporaryDirectory() as state:
            with tempfile.NamedTemporaryFile(dir=state) as host_file:
                host_file.write(b"host descriptor fixture")
                host_file.flush()
                host_file.seek(0)
                launch_env = dict(os.environ, XDG_STATE_HOME=state,
                                  PROBE_FD=str(host_file.fileno()), PROBE_FILE=host_file.name)
                launch_env.pop("KASANAGI_SESSION", None)
                launch_env.pop("KASANAGI_TASK", None)
                subprocess.run([str(args.probe.resolve()), str(args.kusanagi.resolve()), "--production-worker"],
                               env=launch_env, pass_fds=(host_file.fileno(),), check=True, timeout=30)
    else:
        inside(args.port, args.marker)


if __name__ == "__main__":
    main()
