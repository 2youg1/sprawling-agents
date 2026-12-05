// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::process::Command;

use kernel::{Address, RunId};
use runtime::{Backlog, Started};

#[test]
#[expect(clippy::disallowed_methods, reason = "test fixture (child D4)")]
fn a_released_command_is_let_go_without_reaching_another_run() {
    let backlog = Backlog::with_window(runtime::PollBudget::new(1, 1));
    let addr = Address::parse("vault/room1").unwrap();
    let (ended, other) = (RunId::from_bytes([1; 16]), RunId::from_bytes([2; 16]));
    let mut slow = if cfg!(windows) {
        let mut command = Command::new("ping");
        command.args(["-n", "2", "127.0.0.1"]);
        command
    } else {
        let mut command = Command::new("sleep");
        command.arg("1");
        command
    };
    slow.current_dir(std::env::temp_dir());
    let started = backlog.run(ended, &addr, "slow".to_owned(), slow).unwrap();
    assert!(matches!(started, Started::Backgrounded { .. }));
    assert_eq!(backlog.release(ended), 1);
    for _ in 0..500 {
        assert!(backlog.harvest(other).unwrap().is_empty());
        if backlog.standing(&addr).unwrap().is_empty() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("a released command that stopped is still in the table");
}
