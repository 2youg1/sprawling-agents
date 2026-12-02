# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

from contextlib import closing
from multiprocessing import get_context
import os
from pathlib import Path
import sqlite3
from tempfile import TemporaryDirectory
from typing import NamedTuple
import unittest


class ProjectState(NamedTuple):
    project: str
    epoch: int
    outbox: list[tuple[str, int, str, str]]
    receipts: list[tuple[str, str]]


def seed_project(path, project, reader):
    with closing(sqlite3.connect(path, isolation_level=None)) as database:
        database.execute("PRAGMA journal_mode = WAL")
        database.executescript("""
            CREATE TABLE membership (project TEXT PRIMARY KEY, epoch INTEGER NOT NULL);
            CREATE TABLE outbox (
                request TEXT PRIMARY KEY,
                epoch INTEGER NOT NULL,
                reader TEXT NOT NULL,
                status TEXT NOT NULL
            );
            CREATE TABLE receipts (request TEXT PRIMARY KEY, outcome TEXT NOT NULL);
        """)
        database.execute("INSERT INTO membership VALUES (?, 1)", (project,))
        database.execute("INSERT INTO outbox VALUES ('note', 1, ?, 'queued')", (reader,))


def change_membership_and_exit(path, commit):
    with closing(sqlite3.connect(path, isolation_level=None)) as database:
        database.execute("PRAGMA synchronous = FULL")
        database.execute("PRAGMA cache_size = 1")
        database.execute("PRAGMA wal_autocheckpoint = 0")
        database.execute("BEGIN IMMEDIATE")
        database.execute("UPDATE membership SET epoch = 2")
        database.execute("UPDATE outbox SET status = 'held' WHERE request = 'note'")
        database.execute("INSERT INTO receipts VALUES ('note', 'held for changed readers')")
        if commit:
            database.execute("COMMIT")
        os._exit(73)


def read_project(path):
    with closing(sqlite3.connect(path)) as database:
        database.execute("BEGIN")
        project, epoch = database.execute("SELECT project, epoch FROM membership").fetchone()
        outbox = database.execute("SELECT * FROM outbox ORDER BY request").fetchall()
        receipts = database.execute("SELECT * FROM receipts ORDER BY request").fetchall()
        return ProjectState(project, epoch, outbox, receipts)


def copy_project(source, target):
    with closing(sqlite3.connect(source)) as database, closing(sqlite3.connect(target)) as copy:
        database.backup(copy)


def eligible_requests(state, current_checkpoint):
    if (state.project, state.epoch) != current_checkpoint:
        raise PermissionError("Project and epoch must match an independent current checkpoint")
    return [
        request
        for request, epoch, _, status in state.outbox
        if epoch == state.epoch and status == "queued"
    ]


class RecoveryProbe(unittest.TestCase):
    def exit_writer(self, project_db, commit):
        process = get_context("spawn").Process(
            target=change_membership_and_exit, args=(project_db, commit)
        )
        with closing(process):
            process.start()
            process.join(10)
            if process.is_alive():
                process.kill()
                process.join()
                self.fail("SQLite writer did not reach the interruption point")
            self.assertEqual(process.exitcode, 73)
        self.assertGreater(project_db.with_suffix(".db-wal").stat().st_size, 32)

    def test_transaction_and_project_restore(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            project_a = root / "a.db"
            project_b = root / "b.db"
            old_a = root / "old-a.db"
            seed_project(project_a, "project-a", "reader-a")
            seed_project(project_b, "project-b", "reader-b")
            initial_a = ProjectState("project-a", 1, [("note", 1, "reader-a", "queued")], [])
            initial_b = ProjectState("project-b", 1, [("note", 1, "reader-b", "queued")], [])
            self.assertEqual(read_project(project_a), initial_a)
            self.assertEqual(eligible_requests(read_project(project_a), ("project-a", 1)), ["note"])
            copy_project(project_a, old_a)

            self.exit_writer(project_a, commit=False)
            self.assertEqual(read_project(project_a), initial_a)
            self.exit_writer(project_a, commit=True)
            current_a = ProjectState(
                "project-a", 2, [("note", 1, "reader-a", "held")],
                [("note", "held for changed readers")],
            )
            self.assertEqual(read_project(project_a), current_a)
            self.assertEqual(read_project(project_b), initial_b)
            current_checkpoint = ("project-a", 2)

            restored_dir = root / "restored"
            restored_dir.mkdir()
            restored_a = restored_dir / "a.db"
            copy_project(project_a, restored_a)
            self.assertEqual(list(restored_dir.iterdir()), [restored_a])
            self.assertEqual(read_project(restored_a), current_a)
            copy_project(old_a, restored_a)
            self.assertEqual(read_project(restored_a), initial_a)

            self.assertEqual(eligible_requests(current_a, current_checkpoint), [])
            with self.assertRaises(PermissionError):
                eligible_requests(read_project(restored_a), None)
            with self.assertRaises(PermissionError):
                eligible_requests(read_project(restored_a), current_checkpoint)
            with self.assertRaises(PermissionError):
                eligible_requests(read_project(project_b), ("project-a", 1))


if __name__ == "__main__":
    unittest.main(verbosity=2)
