# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

from collections import Counter
from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import sys
from urllib.error import HTTPError, URLError
from urllib.parse import quote, urlencode
from urllib.request import Request, urlopen


LABEL = "upstream-watch"
MARKER = "<!-- upstream-watch -->"
BOT = "github-actions[bot]"
CONTENTS_MEDIA_TYPE = "application/vnd.github.object+json"
PROJECT = re.compile(r"\[[^\]]+\]\(https://github\.com/([\w.-]+/[\w.-]+)\)")
WATERMARK = re.compile(r"[0-9a-fA-F]{12,40}")
COMMIT = re.compile(r"[0-9a-f]{40}")


class ApiError(Exception):
    def __init__(self, path, reason, status=None):
        super().__init__(f"{path}: {reason}")
        self.status = status


class Github:
    def __init__(self, token=None):
        self.token = token

    def request(self, path, method="GET", body=None, *, accept="application/vnd.github+json"):
        request = Request(
            "https://api.github.com/" + path,
            data=json.dumps(body).encode() if body is not None else None,
            headers={
                "Accept": accept,
                "Content-Type": "application/json",
                "User-Agent": "sprawling-upstream-watch",
                "X-GitHub-Api-Version": "2022-11-28",
            },
            method=method,
        )
        if self.token:
            request.add_unredirected_header("Authorization", f"Bearer {self.token}")
        try:
            with urlopen(request, timeout=10) as response:
                return json.load(response)
        except HTTPError as error:
            raise ApiError(path, f"HTTP {error.code}", error.code) from error
        except (URLError, TimeoutError, ValueError) as error:
            raise ApiError(path, type(error).__name__) from error


@dataclass(frozen=True)
class Watch:
    repo: str
    path: str
    tracked: str
    followed: str

    @property
    def title(self):
        return f"upstream watch: {self.repo} {self.path} moved"


def watches(document):
    for number, line in enumerate(document.splitlines(), start=1):
        if not line.startswith("| [") or "github.com/" not in line:
            continue
        cells = [cell.strip() for cell in line.split("|")]
        if len(cells) != 7:
            raise ValueError(f"docs/third-party.md:{number}: expected five watch columns")
        project = PROJECT.fullmatch(cells[1])
        path = re.fullmatch(r"`([^ `,]+)`", cells[-3])
        tracked = cells[-2].strip("`").strip()
        if not (project and path and WATERMARK.fullmatch(tracked)):
            raise ValueError(f"docs/third-party.md:{number}: expected one GitHub project, path and watermark")
        yield Watch(project[1], path[1], tracked.lower(), cells[3])


def observe(upstream, watch):
    base = f"repos/{watch.repo}"
    history = f"{base}/commits?" + urlencode({"path": watch.path, "per_page": 1})
    commits = upstream.request(history)
    if not isinstance(commits, list):
        raise ApiError(history, "expected a commit list")
    head = None
    if commits:
        if not isinstance(commits[0], dict):
            raise ApiError(history, "expected the first commit to be an object")
        head = commits[0].get("sha")
        if not (isinstance(head, str) and COMMIT.fullmatch(head)):
            raise ApiError(history, "expected a 40-character lowercase hexadecimal commit SHA")
    if head and head.startswith(watch.tracked):
        return "unchanged", head
    contents = f"{base}/contents/{quote(watch.path.rstrip('/'))}"
    if head:
        contents += f"?ref={head}"
    try:
        upstream.request(contents, accept=CONTENTS_MEDIA_TYPE)
    except ApiError as error:
        if error.status != 404:
            raise
        return "missing", head
    if not head:
        raise ApiError(history, "the path exists but its commit history is empty")
    return "moved", head


def issue_body(watch, state, head):
    project = f"https://github.com/{watch.repo}"
    if state == "missing":
        movement = (
            f"`{watch.path}` is missing from the default branch of [{watch.repo}]({project}).\n\n"
            "Confirm its replacement and update the watched path in docs/third-party.md."
        )
    else:
        movement = (
            f"`{watch.path}` in [{watch.repo}]({project}) has moved past `{watch.tracked}`.\n\n"
            "Re-check the followed fact. Advance the watermark in the change-set that records the review."
        )
    comparison = ""
    if head:
        comparison = (
            f"\n\n- latest path commit: [`{head[:12]}`]({project}/commit/{head})\n"
            f"- compare: <{project}/compare/{watch.tracked}...{head}>"
        )
    return (
        f"{MARKER}\n\n## What moved\n\n{movement}{comparison}\n\n"
        f"## What is followed there\n\n{watch.followed}\n"
    )


def open_reports(github, repo):
    issues = {}
    page = 1
    while True:
        path = f"repos/{repo}/issues?state=open&labels={LABEL}&per_page=100&page={page}"
        batch = github.request(path)
        if not isinstance(batch, list):
            raise ApiError(path, "expected an issue list")
        for index, issue in enumerate(batch, start=1):
            validate_issue(path, index, issue)
            body = issue["body"] or ""
            if (
                issue["user"]["login"] == BOT
                and "pull_request" not in issue
                and (body.startswith(MARKER) or body.startswith("## What moved\n\n"))
            ):
                issues.setdefault(issue["title"], issue)
        if len(batch) < 100:
            return issues
        page += 1


def validate_issue(path, index, issue):
    if not isinstance(issue, dict):
        raise ApiError(path, f"issue {index}: expected an object")
    if not isinstance(issue.get("title"), str):
        raise ApiError(path, f"issue {index}: expected a string title")
    number = issue.get("number")
    if type(number) is not int or number <= 0:
        raise ApiError(path, f"issue {index}: expected a positive integer number")
    if "body" not in issue or not isinstance(issue["body"], (str, type(None))):
        raise ApiError(path, f"issue {index}: expected a string or null body")
    user = issue.get("user")
    if not isinstance(user, dict) or not isinstance(user.get("login"), str):
        raise ApiError(path, f"issue {index}: expected a user object with a string login")


def ensure_label(github, repo):
    try:
        github.request(f"repos/{repo}/labels/{LABEL}")
    except ApiError as error:
        if error.status != 404:
            raise
        github.request(
            f"repos/{repo}/labels",
            "POST",
            {"name": LABEL, "color": "ededed", "description": "Changes in watched upstream paths"},
        )


def run(github, upstream, repo, rows):
    counts = Counter()
    try:
        issues = open_reports(github, repo)
    except ApiError as error:
        issues = None
        counts["failed"] += 1
        print(f"Open reports unavailable. This run is read-only: {error}", file=sys.stderr)
    label_ready = False
    for watch in rows:
        try:
            state, head = observe(upstream, watch)
            if state != "unchanged" and issues is not None:
                body = issue_body(watch, state, head)
                issue = issues.get(watch.title)
                if issue is None:
                    if not label_ready:
                        ensure_label(github, repo)
                        label_ready = True
                    issues[watch.title] = github.request(
                        f"repos/{repo}/issues",
                        "POST",
                        {"title": watch.title, "body": body, "labels": [LABEL]},
                    )
                elif issue["body"] != body:
                    github.request(f"repos/{repo}/issues/{issue['number']}", "PATCH", {"body": body})
                    issue["body"] = body
            print(f"{watch.repo} {watch.path}: {state} ({head or 'no path history'})")
            counts[state] += 1
        except ApiError as error:
            counts["failed"] += 1
            print(f"{watch.repo} {watch.path}: {error}", file=sys.stderr)
    print(
        f"Upstream watch: {counts['unchanged']} unchanged, {counts['moved']} moved, "
        f"{counts['missing']} missing, {counts['failed']} failed"
    )
    return 1 if counts["failed"] else 0


def main():
    repo = os.environ["GITHUB_REPOSITORY"]
    try:
        rows = list(watches(Path("docs/third-party.md").read_text(encoding="utf-8")))
        return run(Github(os.environ["GH_TOKEN"]), Github(), repo, rows)
    except ValueError as error:
        print(error, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
