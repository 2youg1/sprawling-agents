# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import json
import os
from pathlib import Path
import selectors
import subprocess
import sys
import time


CONFIG = '''approval_policy = "never"
sandbox_mode = "read-only"
web_search = "disabled"
model_provider = "offline-fixture"

[model_providers.offline-fixture]
name = "Offline fixture"
base_url = "http://127.0.0.1:9/v1"
wire_api = "responses"

[mcp_servers.kasanagi]
command = "/tools/kusanagi"
env_vars = ["KASANAGI_SESSION"]
required = true
'''


class AppServer:
    def __init__(self, process):
        self.process = process
        self.pending = bytearray()
        self.watch = selectors.DefaultSelector()
        self.watch.register(process.stdout, selectors.EVENT_READ)
        self.sequence = 0

    def tell(self, method, params=None, request=None):
        message = {"method": method}
        if request is not None:
            message["id"] = request
        if params is not None:
            message["params"] = params
        self.process.stdin.write((json.dumps(message) + "\n").encode())

    def call(self, method, params):
        self.sequence += 1
        self.tell(method, params, self.sequence)
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            while b"\n" in self.pending:
                line, _, rest = self.pending.partition(b"\n")
                self.pending[:] = rest
                response = json.loads(line)
                if response.get("id") != self.sequence:
                    continue
                if "error" in response:
                    raise ValueError(f"Codex could not complete {method}")
                return response["result"]
            if self.watch.select(timeout=0.1):
                data = os.read(self.process.stdout.fileno(), 65536)
                if not data:
                    raise EOFError(method)
                if len(self.pending) + len(data) > 1_048_576:
                    raise ValueError("Unexpected oversized Codex probe reply")
                self.pending.extend(data)
        raise TimeoutError(method)


def connect(server):
    server.call("initialize", {
        "clientInfo": {"name": "kasanagi-fixture", "version": "1.0.0"},
        "capabilities": {"experimentalApi": True},
    })
    server.tell("initialized")
    return server.call("thread/start", {
        "cwd": "/work", "ephemeral": True, "approvalPolicy": "never", "sandbox": "read-only",
    })["thread"]["id"]


def tools(server, thread):
    catalog = server.call("mcpServerStatus/list", {"threadId": thread, "serverName": "kasanagi"})
    matches = [entry for entry in catalog["data"] if entry["name"] == "kasanagi"]
    if len(matches) != 1:
        raise ValueError("Codex did not discover the Kasanagi MCP connection")
    return matches[0]["tools"]


def call_tool(server, thread, tool, arguments):
    return server.call("mcpServer/tool/call", {
        "threadId": thread, "server": "kasanagi", "tool": tool, "arguments": arguments,
    })


def verify(server, thread, fixture):
    expected = {"paragraph_get", "draft_create"} if fixture else set()
    if set(tools(server, thread)) != expected:
        raise ValueError("Codex discovered a different tool scope than the Project authorized")
    if fixture is None:
        print("Codex connected over stdio and discovered no tools without a Project grant")
        return

    def call(tool, arguments):
        return call_tool(server, thread, tool, arguments)

    allowed = call("paragraph_get", fixture["approved"])
    if allowed["structuredContent"]["body"] != fixture["passage"]:
        raise ValueError("Codex did not receive the exact selected passage")
    denied = call("paragraph_get", fixture["unapproved"])
    if denied.get("isError") is not True or denied["structuredContent"]["code"] != "E_CAPABILITY_RESOURCE":
        raise ValueError("Codex could access a second passage without authorization")
    draft = dict(fixture["approved"], body=fixture["draft"], request_key=f"{1:032x}")
    original = call("draft_create", draft)["structuredContent"]
    replay = call("draft_create", draft)["structuredContent"]
    if not isinstance(original.get("receipt"), str) or original["receipt"] != replay.get("receipt") or not replay.get("replayed"):
        raise ValueError("The Codex draft replay did not preserve the original receipt")
    print("Codex read the selected passage, was denied another and retried one draft safely")


def bridge(server, thread):
    print(json.dumps({"ready": True}), flush=True)
    while line := sys.stdin.readline(1_048_577):
        if not line.endswith("\n") or len(line) > 1_048_576:
            raise ValueError("Unexpected oversized probe command")
        message = json.loads(line)
        if message["kind"] == "list":
            result = {"tools": list(tools(server, thread).values())}
        elif message["kind"] == "call":
            response = call_tool(server, thread, message["name"], message["arguments"])
            result = response["structuredContent"]
        else:
            raise ValueError("Unknown probe command")
        print(json.dumps(result), flush=True)


def main():
    invitation = sys.stdin.readline(4096).rstrip("\n")
    fixture = json.loads(sys.stdin.readline(1_048_576))
    if fixture and Path(fixture["store_directory"]).exists():
        raise ValueError("The Codex fixture can see the encrypted Project directory")
    config = Path.home() / ".codex" / "config.toml"
    config.parent.mkdir(mode=0o700)
    config.write_text(CONFIG, encoding="utf-8")
    env = dict(os.environ)
    if invitation:
        env["KASANAGI_SESSION"] = invitation
    with subprocess.Popen(
        ["/tools/codex", "app-server", "--stdio"], env=env, bufsize=0,
        stdin=subprocess.PIPE, stdout=subprocess.PIPE,
    ) as process:
        try:
            server = AppServer(process)
            thread = connect(server)
            if sys.argv[1] == "bridge":
                bridge(server, thread)
            else:
                verify(server, thread, fixture)
        finally:
            process.stdin.close()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()


if __name__ == "__main__":
    main()
