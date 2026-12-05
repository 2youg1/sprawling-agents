// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use citysim::{Half, Suite, Task};
use kernel::Locator;

fn locator(seed: u8) -> Locator {
    Locator::parse(&format!("cas:b3-{}", format!("{seed:02x}").repeat(32))).unwrap()
}

fn corpus() -> Vec<Task> {
    let mut tasks = Vec::new();
    for n in 0..6u8 {
        tasks.push(Task {
            id: format!("task-{n}"),
            at: locator(n),
            half: if n < 4 { Half::HeldIn } else { Half::HeldOut },
        });
    }
    tasks
}

#[test]
fn a_task_in_both_halves_is_refused_when_the_suite_is_built() {
    let mut leaking = corpus();
    leaking.push(Task {
        id: "task-0".to_owned(),
        at: locator(9),
        half: Half::HeldOut,
    });
    let Err(refusal) = Suite::new(leaking) else {
        panic!("the same id twice is leakage, whichever half the copy landed in");
    };
    assert!(
        refusal.subject().contains("task-0"),
        "the refusal names the task that appears twice: {}",
        refusal.subject()
    );
}
