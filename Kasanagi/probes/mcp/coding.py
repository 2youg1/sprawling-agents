# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

from http.server import BaseHTTPRequestHandler, HTTPServer
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from threading import Thread


CASES = {
    "sku": (
        "Normalize stock codes by removing spaces at both ends and converting to lowercase. "
        "Run the stock-code regression tests and return the exact Git patch and test outcome.",
        "def normalize(code):\n    return code.lower()\n",
        "def normalize(code):\n    return code.strip().lower()\n",
        "from sku import normalize\n"
        "from unittest import TestCase\n\n"
        "class StockCodes(TestCase):\n"
        "    def test_canonical_case(self):\n        self.assertEqual(normalize('ABC-12'), 'abc-12')\n"
        "    def test_padding(self):\n        self.assertEqual(normalize(' ABC-12  '), 'abc-12')\n",
    ),
    "totals": (
        "Calculate the order line total in integer cents from unit cost and quantity. "
        "Run the order-total regression tests and return the exact Git patch and test outcome.",
        "def line_total(unit_cents, quantity):\n    return unit_cents + quantity\n",
        "def line_total(unit_cents, quantity):\n    return unit_cents * quantity\n",
        "from totals import line_total\n"
        "from unittest import TestCase\n\n"
        "class OrderTotals(TestCase):\n"
        "    def test_quantity(self):\n        self.assertEqual(line_total(159, 3), 477)\n"
        "    def test_empty_order(self):\n        self.assertEqual(line_total(159, 0), 0)\n",
    ),
}
ENV = {
    "PATH": "/tools:/usr/bin",
    "HOME": "/tmp",
    "LC_ALL": "C",
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_CONFIG_GLOBAL": "/dev/null",
    "GIT_TERMINAL_PROMPT": "0",
    "GIT_AUTHOR_DATE": "2026-01-01T00:00:00Z",
    "GIT_COMMITTER_DATE": "2026-01-01T00:00:00Z",
}
BASE = Path("/work/baseline")
PATCHES = Path("/work/reviewed")


def command(directory, *args):
    result = subprocess.run(args, cwd=directory, env=ENV, text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=10)
    if result.returncode != 0:
        raise ValueError(f"{args} exited {result.returncode}: {result.stdout}")
    return result


def setup_baseline():
    BASE.mkdir()
    command(BASE, "git", "init", "-q", "-b", "main")
    for name, (_, before, _, tests) in CASES.items():
        (BASE / f"{name}.py").write_text(before, encoding="utf-8")
        (BASE / f"test_{name}.py").write_text(tests, encoding="utf-8")
    command(BASE, "git", "add", ".")
    command(BASE, "git", "-c", "user.name=Fixture", "-c", "user.email=probe@example.invalid",
            "commit", "-qm", "Synthetic stock and order fixtures")


def steps(name, before, after):
    initial = "\n".join([
        "from pathlib import Path",
        "from subprocess import run, STDOUT, PIPE",
        "assert not Path('/work').exists() and not Path('/tmp/state').exists()",
        f"print(Path({name + '.py'!r}).read_text(), end='')",
        f"test = run(['/usr/bin/python3', '-B', '-m', 'unittest', 'test_{name}'], stdout=PIPE, stderr=STDOUT, text=True)",
        "print(f'Baseline test exit: {test.returncode}')",
        "print(test.stdout, end='')",
    ])
    repair = "\n".join([
        f"source = Path({name + '.py'!r})",
        f"assert source.read_text() == {before!r}",
        f"source.write_text({after!r})",
        f"test = run(['/usr/bin/python3', '-B', '-m', 'unittest', 'test_{name}'], stdout=PIPE, stderr=STDOUT, text=True)",
        "assert test.returncode == 0, test.stdout",
        "run(['git', 'diff', '--check'], check=True)",
        "patch = run(['git', 'diff', '--no-ext-diff', '--no-color'], stdout=PIPE, text=True, check=True)",
        "head = run(['git', 'rev-parse', 'HEAD'], stdout=PIPE, text=True, check=True)",
        f"print('Case: {name}')",
        "print('Base commit: ' + head.stdout.strip())",
        f"print('Command: python3 -B -m unittest test_{name}')",
        "print('Baseline test exit: 1')",
        "print(f'Fixed test exit: {test.returncode}')",
        "print(test.stdout, end='')",
        "print('Git patch:')",
        "print(patch.stdout, end='')",
    ])
    return initial, repair


def tool_output(messages, tool_id):
    latest = messages[-1]
    if latest["role"] != "user" or len(latest["content"]) != 1:
        raise ValueError("expected exactly one Python result")
    result = latest["content"][0]
    if result.get("type") != "tool_result" or result.get("tool_use_id") != tool_id or result.get("is_error"):
        raise ValueError("expected a successful result from the selected Python tool wave")
    if isinstance(result["content"], str):
        return result["content"]
    return "".join(block["text"] for block in result["content"] if block["type"] == "text")


class CodingModel(BaseHTTPRequestHandler):
    def do_POST(self):
        try:
            request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            body = self.response(request)
        except (ValueError, KeyError, TypeError) as problem:
            self.server.problem = str(problem)
            self.send_error(400)
            return
        payload = json.dumps(body).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def response(self, request):
        model = self.server
        messages = request["messages"]
        if (self.path != "/v1/messages" or request.get("model") != "fixture/coding"
                or messages[0] != {"role": "user", "content": model.prompt}
                or [tool["name"] for tool in request["tools"]] != ["python"]):
            raise ValueError("unexpected model destination, task, or tool set")
        model.calls += 1
        if model.calls == 1 and len(messages) == 1:
            return self.python("baseline", model.steps[0])
        if model.calls == 2 and len(messages) == 3:
            observed = tool_output(messages, "baseline")
            if not observed.startswith(model.before) or "Baseline test exit: 1\n" not in observed:
                raise ValueError("the baseline regression was not reproduced")
            return self.python("fix", model.steps[1])
        if model.calls == 3 and len(messages) == 5:
            report = tool_output(messages, "fix")
            if "Fixed test exit: 0\n" not in report or "Git patch:\ndiff --git " not in report:
                raise ValueError("the worker did not generate a passing Git patch")
            model.report = report
            return {"stop_reason": "end_turn", "content": [{"type": "text", "text": report}]}
        raise ValueError("unexpected model request sequence")

    @staticmethod
    def python(tool_id, code):
        return {"stop_reason": "tool_use", "content": [
            {"type": "tool_use", "name": "python", "id": tool_id, "input": {"code": code}}]}

    def log_message(self, *_args):
        pass


def isolated_mei(directory, prompt, name):
    libraries = (Path("/usr"), Path("/lib"), Path("/lib64"))
    mounts = [arg for path in libraries if path.is_dir()
              for arg in ("--ro-bind", str(path), str(path))]
    return subprocess.run(
        ["/usr/bin/bwrap", "--unshare-user", "--unshare-net", "--unshare-pid", "--unshare-ipc",
         "--disable-userns", "--cap-drop", "ALL", "--die-with-parent", "--clearenv",
         *mounts, "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp",
         "--dir", "/bin", "--symlink", "/usr/bin/sh", "/bin/sh",
         "--dir", "/tools", "--ro-bind", "/tools/mei", "/tools/mei",
         "--ro-bind", "/tools/uv", "/tools/uv",
         "--ro-bind", "/tools/coding.py", "/tools/coding.py",
         "--bind", str(directory), "/repo", "--chdir", "/repo",
         "/usr/bin/python3", "/tools/coding.py", "model", name],
        input=prompt, capture_output=True, text=True, timeout=25,
    )


def local_model(name):
    prompt = sys.stdin.read()
    expected, before, after, _ = CASES[name]
    if prompt != expected:
        raise ValueError("unexpected Project task input")
    with HTTPServer(("127.0.0.1", 0), CodingModel) as model:
        model.prompt = prompt
        model.before = before
        model.steps = steps(name, before, after)
        model.report = None
        model.problem = None
        model.calls = 0
        server = Thread(target=model.serve_forever)
        server.start()
        try:
            result = subprocess.run(
                ["/tools/mei", "-p", prompt], stdin=subprocess.DEVNULL,
                capture_output=True, text=True, timeout=20,
                env=dict(ENV, MEI_DOCTOR_DIR="/tmp/doctor", HARNESS_MODEL="fixture/coding",
                         ANTHROPIC_BASE_URL=f"http://127.0.0.1:{model.server_port}"),
            )
        finally:
            model.shutdown()
            server.join()
    if result.returncode or model.calls != 3 or not model.report or result.stdout != model.report:
        raise ValueError(f"Mei did not return the observed tool result: {model.problem}\n{result.stderr}")
    sys.stdout.write(result.stdout)


def worker():
    prompt = sys.stdin.read()
    selected = [name for name, case in CASES.items() if case[0] == prompt]
    if len(selected) != 1:
        raise ValueError("Mei was not given an approved coding passage from the fixture")
    name, = selected
    with tempfile.TemporaryDirectory(prefix=f"{name}-", dir="/work") as path:
        directory = Path(path) / "repo"
        command(BASE, "git", "clone", "-q", "--no-hardlinks", str(BASE), str(directory))
        command(directory, "git", "remote", "remove", "origin")
        result = isolated_mei(directory, prompt, name)
        if result.returncode:
            raise ValueError(f"isolated Mei exited {result.returncode}: {result.stderr}")
        patch = command(directory, "git", "diff", "--no-ext-diff", "--no-color").stdout
        changed = command(directory, "git", "status", "--porcelain").stdout
        test = command(directory, "/usr/bin/python3", "-B", "-m", "unittest", f"test_{name}").stdout
        if (not patch or changed != f" M {name}.py\n" or "Ran 2 tests" not in test
                or result.stdout.partition("Git patch:\n")[2] != patch):
            raise ValueError("independent checkout verification disagreed with Mei's returned Git evidence")
        sys.stdout.write(result.stdout)


def integrate():
    if command(BASE, "git", "status", "--porcelain").stdout:
        raise ValueError("a Worker changed the baseline checkout")
    with tempfile.TemporaryDirectory(prefix="review-", dir="/work") as path:
        checkout = Path(path) / "repo"
        command(BASE, "git", "clone", "-q", "--no-hardlinks", str(BASE), str(checkout))
        for name in CASES:
            patch = str(PATCHES / f"{name}.patch")
            command(checkout, "git", "apply", "--check", patch)
            command(checkout, "git", "apply", patch)
        command(checkout, "git", "diff", "--check")
        tests = command(checkout, "/usr/bin/python3", "-B", "-m", "unittest").stdout
        if "Ran 4 tests" not in tests:
            raise ValueError("the combined patch did not run both suites")
        print("Independent integration of both reviewed Worker patches:\n" + tests, end="")


if __name__ == "__main__":
    if sys.argv[1:] == ["prepare"]:
        setup_baseline()
    elif sys.argv[1:] == ["worker"]:
        worker()
    elif sys.argv[1:] == ["integrate"]:
        integrate()
    elif len(sys.argv) == 3 and sys.argv[1] == "model" and sys.argv[2] in CASES:
        local_model(sys.argv[2])
    else:
        raise SystemExit("expected prepare, worker, integrate or model with a known case")
