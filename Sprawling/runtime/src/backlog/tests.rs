// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code"
)]

use super::Backlog;

#[test]
#[expect(clippy::disallowed_methods, reason = "test fixture (child D4)")]
fn a_run_owns_the_processes_its_commands_started() {
    let backlog = Backlog::with_window(crate::PollBudget::new(1, 1));
    let (mine, other) = (
        kernel::RunId::from_bytes([3; 16]),
        kernel::RunId::from_bytes([4; 16]),
    );
    let mut nested = if cfg!(windows) {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "ping -n 6 127.0.0.1 > NUL"]);
        command
    } else {
        let mut command = std::process::Command::new("sh");
        command.args(["-c", "sleep 5; true"]);
        command
    };
    nested.current_dir(std::env::temp_dir());
    let addr = kernel::Address::parse("vault/room1").unwrap();
    let started = backlog
        .run(mine, &addr, "nested".to_owned(), nested)
        .unwrap();
    assert!(matches!(started, crate::Started::Backgrounded { .. }));

    let followed = |seen: &(usize, u32)| {
        if cfg!(windows) {
            seen.0 >= 2 && seen.1 == 0
        } else {
            *seen == (1, 1)
        }
    };
    let mut seen = (0, u32::MAX);
    for _ in 0..250 {
        let readings = backlog.processes().unwrap();
        assert!(!readings.contains_key(&other));
        seen = readings
            .get(&mine)
            .map_or((0, u32::MAX), |run| (run.pids.len(), run.unfollowed));
        if followed(&seen) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(followed(&seen), "read {seen:?}");
    backlog.release(mine);
    assert!(!backlog.processes().unwrap().contains_key(&mine));
}

#[test]
fn releasing_a_run_stops_a_descendant_that_holds_a_file() {
    check_owners(false);
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
#[test]
fn harvesting_a_leader_cannot_abandon_a_descendant_with_a_lock() {
    check_owners(true);
}

#[expect(
    clippy::disallowed_methods,
    reason = "a test child stays in the process group of its parent"
)]
fn check_owners(leader_exits: bool) {
    use std::fs::File;
    use std::path::Path;
    use std::time::Duration;

    const STAGE: &str = "BACKLOG_DESCENDANT_STAGE";
    let prepare = |stage: &str| {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "backlog::tests::releasing_a_run_stops_a_descendant_that_holds_a_file",
        ]);
        command.env(STAGE, stage);
        command
    };
    let wait = |ready: &dyn Fn() -> bool| {
        (0..500).any(|_| {
            std::thread::sleep(Duration::from_millis(10));
            ready()
        })
    };
    match std::env::var(STAGE).as_deref() {
        Ok("leader") => {
            assert!(wait(&|| Path::new("start").is_file()));
            assert!(prepare("member").status().unwrap().success());
            return;
        }
        Ok("exiting-leader") => {
            assert!(wait(&|| Path::new("start").is_file()));
            drop(prepare("member").spawn().unwrap());
            return;
        }
        Ok("member") => {
            let held = File::create("held").unwrap();
            held.lock().unwrap();
            File::create("ready").unwrap();
            wait(&|| !Path::new("start").is_file());
            return;
        }
        _ => {}
    }
    let backlog = Backlog::with_window(crate::PollBudget::new(1, 1));
    let start = |id, room: &str, stage| {
        let dir = tempfile::tempdir().unwrap();
        let mut leader = prepare(stage);
        leader.current_dir(dir.path());
        let run = kernel::RunId::from_bytes([id; 16]);
        let scope = kernel::Address::parse(room).unwrap();
        let started = backlog.run(run, &scope, "tree".to_owned(), leader).unwrap();
        assert!(matches!(started, crate::Started::Backgrounded { .. }));
        File::create(dir.path().join("start")).unwrap();
        assert!(wait(&|| dir.path().join("ready").is_file()));
        let held = File::options()
            .read(true)
            .write(true)
            .open(dir.path().join("held"))
            .unwrap();
        assert!(matches!(
            held.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        (run, dir, held)
    };
    let release = |(run, dir, held): (kernel::RunId, tempfile::TempDir, File), active| {
        assert_eq!(backlog.release(run), active);
        assert_eq!(backlog.release(run), 0);
        let freed = (0..100).any(|_| {
            std::thread::sleep(Duration::from_millis(10));
            assert!(backlog.harvest(run).unwrap().is_empty());
            held.try_lock().is_ok()
        });
        std::fs::remove_file(dir.path().join("start")).unwrap();
        assert!(
            freed,
            "a released command left a descendant holding the file"
        );
    };
    let stage = if leader_exits {
        "exiting-leader"
    } else {
        "leader"
    };
    let first = start(7, "lab/one", stage);
    let other = start(8, "lab/two", "leader");
    if leader_exits {
        assert!(wait(&|| {
            let done = backlog.harvest(first.0).unwrap();
            let Some(leader) = done.first() else {
                return false;
            };
            assert_eq!(leader.exit, crate::Exit::Ended { code: 0 });
            true
        }));
    }
    release(first, usize::from(!leader_exits));
    assert!(matches!(
        other.2.try_lock(),
        Err(std::fs::TryLockError::WouldBlock)
    ));
    release(other, 1);
}
