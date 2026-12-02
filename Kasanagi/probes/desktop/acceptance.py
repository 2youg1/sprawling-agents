# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
from collections import deque
from functools import partial
import os
from pathlib import Path
import re
import signal
import subprocess
from tempfile import TemporaryDirectory
import time


ACCESSIBLE = "org.a11y.atspi.Accessible"
REGISTRY = "org.a11y.atspi.Registry"
ROOT = "/org/a11y/atspi/accessible/root"
PASSPHRASE = "Disposable desktop acceptance passphrase"
PARAGRAPH = "Return the umbrella to the library after closing. 雨伞归还。"
NOTE = "Keep the selected paragraph and its reading position. 保留阅读位置。"
ROLE_RESULT = "Worker review: Return the umbrella to the library"


def wait_for(probe, label):
    deadline = time.monotonic() + 35
    while time.monotonic() < deadline:
        result = probe()
        if result:
            return result
        time.sleep(0.15)
    raise RuntimeError(f"Timed out waiting for {label}")


def command(*items, env=None):
    return subprocess.run(
        items, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        check=True, timeout=12,
    ).stdout


class NativeWindow:
    def __init__(self, directory):
        address_file = directory / "session"
        wait_for(address_file.is_file, "the disposable desktop D-Bus session")
        env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address_file.read_text().strip())
        bus = command(
            "gdbus", "call", "--session", "--dest", "org.a11y.Bus", "--object-path",
            "/org/a11y/bus", "--method", "org.a11y.Bus.GetAddress", env=env,
        )
        self.address = bus.split("'")[1]
        pid_file = directory / "pid"
        wait_for(pid_file.is_file, "the desktop process")
        pid = pid_file.read_text().strip()

        def own_window():
            search = subprocess.run(
                ["xdotool", "search", "--onlyvisible", "--limit", "1", "--pid", pid],
                capture_output=True, check=False, text=True, timeout=5,
            )
            return search.stdout.strip() if search.returncode == 0 else None

        self.window = wait_for(own_window, "the native X11 window")

    def bus(self, owner, path, method, *arguments):
        return command(
            "gdbus", "call", "--address", self.address, "--dest", owner,
            "--object-path", path, "--method", method, *arguments,
        )

    def children(self, owner, path):
        children = self.bus(owner, path, ACCESSIBLE + ".GetChildren")
        return re.findall(r"\('([^']+)', (?:objectpath )?'([^']+)'\)", children)

    def controls(self):
        nodes = deque(self.children(REGISTRY, ROOT))
        seen = set()
        while nodes:
            owner, path = nodes.popleft()
            if (owner, path) in seen:
                continue
            seen.add((owner, path))
            value = self.bus(owner, path, "org.freedesktop.DBus.Properties.Get", ACCESSIBLE, "Name")
            name = re.match(r"\(<'(.*)'>,\)", value.strip())
            if name:
                yield name[1], (owner, path)
            nodes.extend(self.children(owner, path))

    def control(self, label):
        def named():
            try:
                return dict(self.controls()).get(label)
            except subprocess.CalledProcessError:
                return None

        return wait_for(named, f"native accessible control {label!r}")

    def click(self, label):
        target = self.control(label)
        accepted = self.bus(*target, "org.a11y.atspi.Action.DoAction", "0")
        if accepted.strip() != "(true,)":
            raise RuntimeError(f"The native control refused the action {label!r}")

    def enter(self, label, text):
        target = self.control(label)
        command("xdotool", "windowraise", self.window, "windowfocus", self.window)
        accepted = self.bus(*target, "org.a11y.atspi.Component.GrabFocus")
        if accepted.strip() != "(true,)":
            raise RuntimeError(f"The native control refused focus {label!r}")
        time.sleep(0.15)
        command("xdotool", "key", "ctrl+a")
        if text.isascii():
            command("xdotool", "type", "--clearmodifiers", "--", text)
        else:
            subprocess.run(
                ["xclip", "-selection", "clipboard", "-in"], input=text, text=True,
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True, timeout=8,
            )
            time.sleep(0.15)
            command("xdotool", "key", "ctrl+v")


def scenario(window, directory):
    window.enter("Project file path", str(directory / "acceptance.kasanagi"))
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Create Project")
    window.enter("Plan title", "Acceptance plan")
    window.click("Create plan")
    window.enter("Page title", "Library returns")
    window.click("Create page")
    window.enter("New paragraph", PARAGRAPH)
    window.click("Add paragraph")
    window.control(PARAGRAPH)
    window.click("Margin notes for paragraph 1")
    window.enter("Margin note draft", NOTE)
    window.click("Review readers")
    window.control("Publish note")
    window.click("Cancel")
    window.control("Review cancelled. The draft is saved on this device.")
    window.click("Close Project")
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Open Project")
    window.click("Acceptance plan")
    window.click("Library returns")
    window.click("Margin notes for paragraph 1")
    window.click("Review readers")
    window.click("Publish note")
    window.control("Margin note published to the local Project.")
    window.control(NOTE)


def role_scenario(window, directory, worker):
    window.enter("Project file path", str(directory / "roles.kasanagi"))
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Create Project")
    window.enter("Plan title", "Acceptance plan")
    window.click("Create plan")
    window.enter("Page title", "Library returns")
    window.click("Create page")
    window.enter("New paragraph", PARAGRAPH)
    window.click("Add paragraph")
    window.click("Margin notes for paragraph 1")

    def review(coordinator):
        window.click("Run local Agent task")
        window.enter("Coordinator executable", str(coordinator))
        window.enter("Secondary Agent executable", str(worker))
        window.enter("Worker executable", str(worker))
        window.enter("Agent task instruction", "Review the umbrella return instruction.")
        window.click("Review task")
        window.control("Start local task")
        window.control(PARAGRAPH)

    review(worker)
    window.click("Cancel")
    window.control("Run local Agent task")
    review(worker)
    window.click("Start local task")
    window.control("The local Agent task has results to review.")
    window.click("Review Agent results")
    window.control(ROLE_RESULT)
    wait_for(
        lambda: any(label.startswith("Receipt ") for label, _ in window.controls()),
        "the durable Worker receipt",
    )
    window.click("Use as draft")
    window.control("Agent result saved as an attributed draft for your review.")
    window.control("Agent draft")
    window.click("Review readers")
    window.click("Publish note")
    window.control("This device · Agent-assisted")
    window.control(ROLE_RESULT)
    review(Path("/usr/bin/true"))
    window.click("Start local task")
    window.control("The local Agent task stopped before an authorized result was returned.")
    window.control("Margin note draft")


def run(binary, directory, drive=scenario):
    env = dict(os.environ, XDG_STATE_HOME=str(directory / "state"), XDG_RUNTIME_DIR=str(directory / "runtime"))
    for child in ("state", "runtime"):
        (directory / child).mkdir(mode=0o700)
    bootstrap = '''
gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
  --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>' >/dev/null
printf '%s\\n' "$DBUS_SESSION_BUS_ADDRESS" > "$1/session"
printf '%s\\n' "$$" > "$1/pid"
exec "$2"
'''
    log = directory / "desktop.log"
    with log.open("w") as output:
        process = subprocess.Popen(
            ["dbus-run-session", "--", "sh", "-ec", bootstrap, "desktop-probe", str(directory), str(binary)],
            env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT,
            start_new_session=True,
        )
        try:
            drive(NativeWindow(directory), directory)
        except (OSError, RuntimeError, subprocess.SubprocessError) as error:
            raise SystemExit(f"Native desktop acceptance failed: {error}\n{log.read_text()[-2500:]}") from error
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.wait(timeout=5)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Exercise the real Linux Kasanagi desktop on an isolated X11 display.")
    parser.add_argument("desktop", type=Path, help="path to the built kasanagi-desktop executable")
    parser.add_argument("--agent-role-executable", type=Path, help="run the local three-role acceptance using the native MCP probe")
    arguments = parser.parse_args()
    if not os.environ.get("DISPLAY"):
        parser.error("start an isolated X11 display before running this check")
    role_program = arguments.agent_role_executable
    drive = scenario if role_program is None else partial(role_scenario, worker=role_program.resolve(strict=True))
    with TemporaryDirectory(prefix="kasanagi-desktop-") as temporary:
        run(arguments.desktop.resolve(strict=True), Path(temporary), drive)
    if role_program is None:
        print("Native desktop created, reopened and published an authorized local note.")
    else:
        print("Native desktop delegated through three isolated Agent roles, reviewed the Worker receipt and published the adopted draft on human approval.")
