# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
from collections import deque
from ctypes import CDLL, POINTER, Structure, Union, byref, c_char_p, c_int, c_long, c_ulong, c_void_p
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
ROLE_RESULT = "Coordinator reviewed: Secondary reviewed: Worker checked the approved Git snapshot."
ATSPI_FOCUSED = 1 << 12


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


class ClientMessage(Structure):
    _fields_ = [("type", c_int), ("serial", c_ulong), ("send_event", c_int),
                ("display", c_void_p), ("window", c_ulong), ("message_type", c_ulong),
                ("format", c_int), ("data", c_long * 5)]


class XEvent(Union):
    _fields_ = [("message", ClientMessage), ("padding", c_long * 24)]


def request_window_close(window):
    x11 = CDLL("libX11.so.6")
    x11.XOpenDisplay.argtypes = [c_char_p]
    x11.XOpenDisplay.restype = c_void_p
    x11.XInternAtom.argtypes = [c_void_p, c_char_p, c_int]
    x11.XInternAtom.restype = c_ulong
    x11.XSendEvent.argtypes = [c_void_p, c_ulong, c_int, c_long, POINTER(XEvent)]
    x11.XCloseDisplay.argtypes = [c_void_p]
    display = x11.XOpenDisplay(None)
    if not display:
        raise RuntimeError("The native display is unavailable")
    try:
        window_id = int(window)
        protocols = x11.XInternAtom(display, b"WM_PROTOCOLS", 0)
        delete = x11.XInternAtom(display, b"WM_DELETE_WINDOW", 0)
        message = ClientMessage(33, 0, 0, display, window_id, protocols, 32, (c_long * 5)(delete))
        event = XEvent(message=message)
        if not x11.XSendEvent(display, window_id, 0, 0, byref(event)):
            raise RuntimeError("The native window refused the close event")
    finally:
        x11.XCloseDisplay(display)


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

    def viewport(self):
        size = dict(re.findall(r"^(WIDTH|HEIGHT)=(\d+)$", command(
            "xdotool", "getwindowgeometry", "--shell", self.window,
        ), re.MULTILINE))
        return int(size["WIDTH"]), int(size["HEIGHT"])

    def bounds(self, target):
        extents = self.bus(*target, "org.a11y.atspi.Component.GetExtents", "1")
        return tuple(map(int, re.findall(r"-?\d+", extents)))

    def click_scrolled(self, label):
        window_width, window_height = self.viewport()
        command("xdotool", "mousemove", "--window", self.window,
                str(window_width // 2), str(window_height // 2))
        for _ in range(40):
            x, y, width, height = self.bounds(self.control(label))
            if 55 <= y and y + height < window_height:
                command("xdotool", "mousemove", "--window", self.window,
                        str(x + width // 2), str(y + height // 2), "click", "1")
                return
            command("xdotool", "click", "5" if y + height >= window_height else "4")
        raise RuntimeError(f"The stacked workspace could not show {label!r}")

    def on_screen(self, label, focused=False):
        window_width, window_height = self.viewport()

        def visible():
            try:
                target = dict(self.controls()).get(label)
                if target is None:
                    return False
                x, y, width, height = self.bounds(target)
                if not (0 <= x and x + width <= window_width and 0 <= y and y + height <= window_height):
                    return False
                if focused:
                    state = self.bus(*target, ACCESSIBLE + ".GetState")
                    bits = re.search(r"uint32 (\d+)", state)
                    return bits is not None and bool(int(bits[1]) & ATSPI_FOCUSED)
                return True
            except subprocess.CalledProcessError:
                return False

        wait_for(visible, f"{label!r} within the native window" + (" with focus" if focused else ""))

    def press(self, label):
        target = self.control(label)
        command("xdotool", "windowraise", self.window, "windowfocus", self.window)
        if self.bus(*target, "org.a11y.atspi.Component.GrabFocus").strip() != "(true,)":
            raise RuntimeError(f"The native control refused focus {label!r}")
        time.sleep(0.15)
        command("xdotool", "key", "Return")
        time.sleep(0.2)

    def wait_closed(self):
        def gone():
            result = subprocess.run(
                ["xdotool", "getwindowname", self.window], capture_output=True,
                check=False, timeout=5,
            )
            return result.returncode != 0

        wait_for(gone, "the native window to finish closing")

    def enter(self, label, text):
        target = self.control(label)
        command("xdotool", "windowraise", self.window, "windowfocus", self.window)
        accepted = self.bus(*target, "org.a11y.atspi.Component.GrabFocus")
        if accepted.strip() != "(true,)":
            raise RuntimeError(f"The native control refused focus {label!r}")
        time.sleep(0.15)
        command("xdotool", "key", "ctrl+a")
        subprocess.run(
            ["xclip", "-selection", "clipboard", "-in"], input=text, text=True,
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True, timeout=8,
        )
        time.sleep(0.15)
        command("xdotool", "key", "ctrl+v")
        time.sleep(0.2)


def scenario(window, directory):
    original = directory / "acceptance.kasanagi"
    window.enter("Project file path", str(original))
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Create Project")
    window.enter("Plan title", "Acceptance plan")
    window.click("Create plan")
    window.enter("Page title", "Library returns")
    window.click("Create page")
    window.enter("New paragraph", PARAGRAPH)
    window.click("Add paragraph")
    window.control(PARAGRAPH)
    window.enter("Page title", "Another page")
    window.click("Create page")
    window.click("Library returns")
    command("xdotool", "windowsize", "--sync", window.window, "700", "500")
    window.click_scrolled("Margin notes for paragraph 1")
    window.on_screen("Margin note draft", focused=True)
    window.enter("Margin note draft", NOTE)
    window.click_scrolled("Review readers")
    window.control("Publish note")
    window.control(NOTE)
    window.control("Fixed audience")
    if not any(label.startswith("This device · ") for label, _ in window.controls()):
        raise RuntimeError("The fixed audience omitted the current device from accessibility")
    window.on_screen("Review readers")
    window.click_scrolled("Cancel")
    window.control("Review cancelled. The draft is saved on this device.")
    window.on_screen("Margin note draft", focused=True)
    window.press("Another page")
    window.on_screen("New paragraph", focused=True)
    window.click("Close Project")
    window.enter("Project file path", str(directory / "another.kasanagi"))
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Create Project")
    window.on_screen("Plan title", focused=True)
    window.click("Close Project")
    window.enter("Project file path", str(original))
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Open Project")
    window.press("Acceptance plan")
    window.press("Library returns")
    window.click_scrolled("Margin notes for paragraph 1")
    window.on_screen("Margin note draft", focused=True)
    window.click_scrolled("Review readers")
    window.control("Publish note")
    window.on_screen("Review readers")
    window.click_scrolled("Publish note")
    window.control("Margin note published to the local Project.")
    window.on_screen("Margin notes for paragraph 1")
    window.control(NOTE)
    command("xdotool", "windowsize", "--sync", window.window, "1220", "810")
    window.click("Page delivery")
    window.click("Create reader group")
    window.click("Attach group to this page")
    window.control("The current reader group is attached to this page.")
    window.click("Close Project")
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Open Project")
    window.click("Acceptance plan")
    window.click("Library returns")
    window.click("Page delivery")
    window.press("Resume group ownership")
    window.control("Initial reader group ownership restored on this device.")


def legacy_scenario(window, directory, fixture):
    first_message = "Synthetic legacy paragraph 在旧版中保存"
    second_message = "Second paragraph from the legacy relay"
    command("xdotool", "windowsize", "--sync", window.window, "1220", "810")
    window.enter("Project file path", str(directory / "legacy.kasanagi"))
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Create Project")
    window.enter("Plan title", "Migration")
    window.click("Create plan")
    window.enter("Page title", "Reviewed old history")
    window.click("Create page")
    window.click("Legacy history")
    window.enter("Old export file", str(fixture / "archive.ksnb"))
    window.enter("Relay copy directory", str(fixture / "relay"))
    window.enter("Old channel name", "alice")
    window.enter("Old export recovery key", (fixture / "recovery.txt").read_text(encoding="utf-8"))
    window.click("Verify and preview")
    window.control(first_message)
    window.control(second_message)
    window.click("Entry 0")
    window.click("This Project device")
    window.click("Save selected local copies")
    window.control("Staged local copies")
    window.click("Done")
    window.click("Close Project")
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Open Project")
    window.click("Migration")
    window.click("Reviewed old history")
    window.click("Legacy history")
    window.control("Staged local copies")
    window.control(first_message)
    labels = dict(window.controls())
    if second_message in labels or not any(label.startswith("Legacy peer ") for label in labels):
        raise RuntimeError("The reopened page must expose only the selected copy and its local source")


def role_scenario(window, directory, worker):
    command("xdotool", "windowsize", "--sync", window.window, "1360", "1000")
    checkout = directory / "role-repository"
    command("git", "init", "--quiet", "--template=", str(checkout))
    (checkout / "library.py").write_text("def due_days():\n    return 7\n")
    command("git", "-C", str(checkout), "add", "library.py")
    command("git", "-C", str(checkout), "-c", "user.name=Acceptance",
            "-c", "user.email=acceptance@example.invalid", "-c", "commit.gpgsign=false",
            "-c", "core.hooksPath=/dev/null", "commit", "--quiet", "-m", "Seed return policy")
    commit = command("git", "-C", str(checkout), "rev-parse", "HEAD").strip()
    window.enter("Project file path", str(directory / "roles.kasanagi"))
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Create Project")
    window.enter("Plan title", "Acceptance plan")
    window.click("Create plan")
    window.enter("Page title", "Library returns")
    window.click("Create page")
    window.click("Repository summary")
    window.enter("Repository folder", str(checkout))
    window.click("Review repository summary")
    window.click("Add reviewed summary")

    def review(coordinator):
        window.click("Run local Agent task")
        window.enter("Coordinator executable", str(coordinator))
        window.enter("Secondary Agent executable", str(worker))
        window.enter("Worker executable", str(worker))
        window.enter("Agent task instruction", "Review the umbrella return instruction.")
        window.click("Review task")
        window.control("Start local task")
        window.control(f"Approved Git commit {commit}")

    review(worker)
    window.press("Cancel")
    window.control("Run local Agent task")
    review(worker)
    window.press("Start local task")
    window.control("Coordinator · Progress")
    window.control("The local Agent task has results to review.")
    window.click("Review Agent results")
    window.control(ROLE_RESULT)
    window.control("Coordinator · Completed")
    window.control("Secondary agent · Completed")
    window.control("Worker · Completed")
    labels = [label for label, _ in window.controls()]
    receipts = {label.removeprefix("Receipt ") for label in labels if label.startswith("Receipt ")}
    forwarded = {label.removeprefix("Forwarded child receipt ") for label in labels
                 if label.startswith("Forwarded child receipt ")}
    if len(forwarded) != 2 or not forwarded <= receipts or labels.count(f"Git commit {commit}") != 3:
        raise RuntimeError("Completed returns omitted a child receipt or the approved Git commit")
    window.press("Use Coordinator result as draft")
    window.control("Agent result saved as an attributed draft for your review.")
    window.control("Agent draft")
    window.click("Review readers")
    window.click("Publish note")
    window.control("This device · Agent-assisted")
    window.control(ROLE_RESULT)
    review(Path("/usr/bin/true"))
    window.press("Start local task")
    window.control("The Agent task stopped before an authorized result was returned.")
    window.control("Margin note draft")
    review(worker)
    window.press("Start local task")
    window.control("Coordinator · Progress")
    window.press("Stop Agent task")
    window.control("The local Agent task has stopped.")
    window.control("Margin note draft")
    review(worker)
    window.press("Start local task")
    window.control("Coordinator · Progress")
    window.press("Close Project")
    window.control("Project closed.")
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Open Project")
    window.control("Project unlocked on this device.")
    window.click("Acceptance plan")
    window.click("Library returns")
    window.click("Margin notes for paragraph 1")
    window.control(ROLE_RESULT)

    review(worker)
    window.press("Start local task")
    window.control("Coordinator · Progress")
    request_window_close(window.window)
    window.wait_closed()


def repository_scenario(window, directory):
    def checkout(name):
        path = directory / name
        command("git", "init", "--quiet", "--template=", str(path))
        command("git", "-C", str(path), "-c", "user.name=Acceptance",
                "-c", "user.email=acceptance@example.invalid", "-c", "commit.gpgsign=false",
                "-c", "core.hooksPath=/dev/null",
                "commit", "--quiet", "--allow-empty", "-m", "Synthetic snapshot")
        return path

    approved = checkout("reviewed-repository")
    (approved / "working-tree.txt").write_text("SYNTHETIC_UNREVIEWED_WORK_TREE")
    other = checkout("second-repository")
    commit = command("git", "-C", str(approved), "rev-parse", "HEAD").strip()
    window.enter("Project file path", str(directory / "repository.kasanagi"))
    window.enter("Project passphrase", PASSPHRASE)
    window.click("Create Project")
    window.enter("Plan title", "Acceptance plan")
    window.click("Create plan")
    window.enter("Page title", "Repository review")
    window.click("Create page")

    def preview(path):
        window.click("Repository summary")
        window.enter("Repository folder", str(path))
        window.click("Review repository summary")

    preview(approved)
    window.control("Add reviewed summary")
    names = [name for name, _ in window.controls()]
    summary = next((name for name in names if f"Revision: {commit}" in name), None)
    if summary is None or str(approved) in summary or "SYNTHETIC_UNREVIEWED_WORK_TREE" in summary:
        raise RuntimeError("The repository review did not show the expected bounded summary")
    window.click("Cancel")
    if any(f"Revision: {commit}" in name for name, _ in window.controls()):
        raise RuntimeError("Cancelling the review added a repository paragraph")
    preview(approved)
    window.click("Add reviewed summary")
    window.control("Run local Agent task")
    window.control("Margin notes for paragraph 1")
    preview(other)
    window.control("This Project is already bound to a different local checkout.")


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
        window = None
        try:
            window = NativeWindow(directory)
            drive(window, directory)
        except (OSError, RuntimeError, subprocess.SubprocessError) as error:
            names = []
            if window is not None:
                try:
                    names = [label for label, _ in window.controls() if label]
                except subprocess.SubprocessError:
                    names = []
            raise SystemExit(f"Native desktop acceptance failed: {error}\nAccessible text: {names[:55]}\n{log.read_text()[-2500:]}") from error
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
    scenario_options = parser.add_mutually_exclusive_group()
    scenario_options.add_argument("--agent-role-executable", type=Path, help="run the local three-role acceptance using the native MCP probe")
    scenario_options.add_argument("--repository", action="store_true", help="review a disposable Git checkout in the native desktop")
    scenario_options.add_argument("--legacy-fixture", type=Path, help="review and import the fixture from legacy_fixture.py")
    arguments = parser.parse_args()
    if not os.environ.get("DISPLAY"):
        parser.error("start an isolated X11 display before running this check")
    role_program = arguments.agent_role_executable
    if role_program is not None:
        drive = partial(role_scenario, worker=role_program.resolve(strict=True))
    elif arguments.legacy_fixture is not None:
        drive = partial(legacy_scenario, fixture=arguments.legacy_fixture.resolve(strict=True))
    else:
        drive = repository_scenario if arguments.repository else scenario
    with TemporaryDirectory(prefix="kasanagi-desktop-") as temporary:
        run(arguments.desktop.resolve(strict=True), Path(temporary), drive)
    if arguments.repository:
        print("Native desktop reviewed and bound an exact repository summary, opened its margin and refused a second checkout.")
    elif arguments.legacy_fixture is not None:
        print("Native desktop exposed the reviewed legacy entries and retained only the selected copy after reopen.")
    elif role_program is None:
        print("Native desktop kept narrow-window focus visible, restored the draft across project switches, and resumed its initial reader group after a trusted reopen.")
    else:
        print("Native desktop verified the scoped role handoffs, published the reviewed Coordinator draft, reopened immediately after Project close, and closed the window during an Agent task.")
