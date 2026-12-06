# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
import unittest
from unittest.mock import Mock

from upstream_watch import ApiError, BOT, MARKER, Watch, issue_body, run, watches


REPO = "owner/project"
BASE = f"repos/{REPO}/issues"
OPEN_REPORTS = f"{BASE}?state=open&labels=upstream-watch&per_page=100&page="
OPEN_PAGE = OPEN_REPORTS + "1"
NEXT_PAGE = OPEN_REPORTS + "2"
HEAD = "a" * 40
LATER = "b" * 40
TRACKED = "c" * 12
FIRST = Watch("vendor/package", "docs/face.md", TRACKED, "the face")
SECOND = Watch("vendor/package", "schema/", TRACKED, "the stable schema")


def report(number, title, body, login=BOT):
    return {"number": number, "title": title, "body": body, "user": {"login": login}}


def run_quietly(github, upstream, rows):
    output = StringIO()
    with redirect_stdout(output), redirect_stderr(output):
        result = run(github, upstream, REPO, rows)
    return result, output.getvalue()


class UpstreamWatchTest(unittest.TestCase):
    def test_refreshes_the_same_bot_issue_and_skips_an_identical_run(self):
        issues = [report(415, FIRST.title, "Wait until a stable release", "maintainer")]

        def local(path, method="GET", body=None):
            if path == OPEN_PAGE:
                return issues
            if path == f"repos/{REPO}/labels/upstream-watch":
                return {}
            if path == BASE and method == "POST":
                issue = report(451, body["title"], body["body"])
                issues.append(issue)
                return issue
            if path == f"{BASE}/451" and method == "PATCH":
                return {}
            raise AssertionError((path, method))

        active_head = HEAD

        def public(path, *, accept=None):
            if "/commits?" in path:
                return [{"sha": active_head}]
            self.assertTrue(path.endswith(f"docs/face.md?ref={active_head}"))
            self.assertEqual(accept, "application/vnd.github.object+json")
            return {"type": "file", "size": 4_473_979, "content": "", "encoding": "none"}

        github = Mock()
        github.request.side_effect = local
        upstream = Mock()
        upstream.request.side_effect = public

        self.assertEqual(run_quietly(github, upstream, [FIRST])[0], 0)
        self.assertEqual(len(issues), 2)
        self.assertTrue(issues[1]["body"].startswith(MARKER))
        self.assertIn(f"{TRACKED}...{HEAD}", issues[1]["body"])

        github.reset_mock()
        self.assertEqual(run_quietly(github, upstream, [FIRST])[0], 0)
        github.request.assert_called_once_with(OPEN_PAGE)

        active_head = LATER
        self.assertEqual(run_quietly(github, upstream, [FIRST])[0], 0)
        path, method, update = github.request.call_args.args
        self.assertEqual((path, method), (f"{BASE}/451", "PATCH"))
        self.assertIn(f"{TRACKED}...{LATER}", update["body"])
        self.assertEqual(issues[0]["body"], "Wait until a stable release")

    def test_records_a_missing_path_and_continues_after_an_access_failure(self):
        github = Mock()
        github.request.side_effect = [
            [report(406, SECOND.title, "## What moved\n\nLegacy report")],
            {},
        ]
        upstream = Mock()
        upstream.request.side_effect = [
            ApiError("history", "HTTP 404", 404),
            [{"sha": HEAD}],
            ApiError("contents", "HTTP 404", 404),
        ]
        status, output = run_quietly(github, upstream, [FIRST, SECOND])
        self.assertEqual(status, 1)
        self.assertIn("1 missing, 1 failed", output)
        path, method, update = github.request.call_args.args
        self.assertEqual((path, method), (f"{BASE}/406", "PATCH"))
        self.assertIn("missing from the default branch", update["body"])
        self.assertIn(f"{TRACKED}...{HEAD}", update["body"])

    def test_observes_paths_without_writing_when_the_issue_list_fails(self):
        github = Mock()
        github.request.side_effect = ApiError("open reports", "HTTP 503", 503)
        upstream = Mock()
        upstream.request.side_effect = [
            [{"sha": HEAD}],
            {"type": "file"},
            [{"sha": TRACKED + "c" * 28}],
        ]
        status, output = run_quietly(github, upstream, [FIRST, SECOND])
        self.assertEqual(status, 1)
        self.assertIn("HTTP 503", output)
        self.assertIn("1 unchanged, 1 moved, 0 missing, 1 failed", output)
        github.request.assert_called_once_with(OPEN_PAGE)

    def test_rejects_malformed_commits_and_observes_the_next_watch(self):
        for history in (
            {"sha": HEAD},
            [None],
            [{}],
            [{"sha": 7}],
            [{"sha": "a" * 39}],
            [{"sha": "A" * 40}],
            [{"sha": "١" + "a" * 39}],
        ):
            with self.subTest(history=history):
                github = Mock()
                github.request.return_value = []
                upstream = Mock()
                upstream.request.side_effect = [history, [{"sha": TRACKED + "c" * 28}]]
                status, output = run_quietly(github, upstream, [FIRST, SECOND])
                self.assertEqual(status, 1)
                self.assertIn("repos/vendor/package/commits?path=docs%2Fface.md", output)
                self.assertIn("expected", output)
                self.assertIn("1 unchanged, 0 moved, 0 missing, 1 failed", output)
                github.request.assert_called_once_with(OPEN_PAGE)
                self.assertEqual(upstream.request.call_count, 2)

    def test_malformed_issue_page_makes_the_entire_run_read_only(self):
        first_page = [report(451, FIRST.title, MARKER)] + [
            report(number, "manual issue", None, "maintainer") for number in range(1, 100)
        ]
        malformed_pages = (
            {"message": "temporarily unavailable"},
            [None],
            [report(True, "bot issue", None)],
            [report(0, "bot issue", None)],
            [report(452, None, None)],
            [report(452, "bot issue", 7)],
            [{"number": 452, "title": "bot issue", "user": {"login": BOT}}],
            [{**report(452, "bot issue", None), "user": None}],
            [report(452, "bot issue", None, login=7)],
        )
        for page in malformed_pages:
            with self.subTest(page=page):
                github = Mock()
                github.request.side_effect = [first_page, page]
                upstream = Mock()
                upstream.request.side_effect = [[{"sha": HEAD}], {}, [{"sha": LATER}], {}]
                status, output = run_quietly(github, upstream, [FIRST, SECOND])
                self.assertEqual(status, 1)
                self.assertIn(NEXT_PAGE, output)
                self.assertIn("expected", output)
                self.assertIn("0 unchanged, 2 moved, 0 missing, 1 failed", output)
                self.assertEqual(
                    [call.args for call in github.request.call_args_list],
                    [(OPEN_PAGE,), (NEXT_PAGE,)],
                )
                self.assertEqual(upstream.request.call_count, 4)

    def test_finds_an_identical_report_on_the_next_page_without_writing(self):
        pull_request = {**report(500, FIRST.title, MARKER), "pull_request": {}}
        github = Mock()
        github.request.side_effect = [
            [pull_request] + [report(number, FIRST.title, None, "maintainer") for number in range(1, 100)],
            [report(501, FIRST.title, issue_body(FIRST, "moved", HEAD))],
        ]
        upstream = Mock()
        upstream.request.side_effect = [[{"sha": HEAD}], {"type": "file"}]
        status, output = run_quietly(github, upstream, [FIRST])
        self.assertEqual(status, 0)
        self.assertIn("0 unchanged, 1 moved, 0 missing, 0 failed", output)
        self.assertEqual(
            [call.args for call in github.request.call_args_list],
            [(OPEN_PAGE,), (NEXT_PAGE,)],
        )

    def test_reads_the_repository_table(self):
        rows = list(watches(Path("docs/third-party.md").read_text(encoding="utf-8")))
        self.assertTrue(rows)
        self.assertEqual(len(rows), len({row.title for row in rows}))
        self.assertIn(
            ("agentclientprotocol/agent-client-protocol", "schema/v1/"),
            {(row.repo, row.path) for row in rows},
        )


if __name__ == "__main__":
    unittest.main()
