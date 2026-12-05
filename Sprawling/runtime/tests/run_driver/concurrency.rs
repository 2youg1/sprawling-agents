// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "test code: this driver names the outcomes it asserts on               and treats the rest as one arm, rather than modelling an               enum the assertion does not reach"
)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::redundant_closure,
    clippy::disallowed_methods,
    reason = "test code"
)]

use kernel::{Address, Payload, TimeMs, ToolCall, ToolName};
use runtime::run::{RunHooks, SafePoint, drive};
use runtime::turn::Interrupt;

use super::support::*;

use super::meeting::*;

#[test]
fn three_reads_a_run_makes_in_one_wave_are_in_flight_together_and_leave_the_serial_ledger() {
    let serial = three_reads_driven(&mut OneByOne(Placed::with(None)));

    let meeting = std::sync::Arc::new(Meeting {
        started: std::sync::Mutex::new(0),
        arrived: std::sync::Condvar::new(),
        fewest_seen: std::sync::Mutex::new(u32::MAX),
    });
    let concurrent = three_reads_driven(&mut Placed::with(Some(meeting.clone())));

    assert_eq!(concurrent.lines, serial.lines);
    assert_eq!(*meeting.fewest_seen.lock().unwrap(), READS);
}

#[test]
fn a_policy_changed_mid_run_gates_the_next_waves_edit() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let room = Address::parse("lab/room1").unwrap();
    std::fs::create_dir_all(root.join("lab").join("room1")).unwrap();
    let kept = root.join("lab").join("room1").join("kept.md");
    std::fs::write(
        &kept,
        "the User's own
",
    )
    .unwrap();
    let plan = plan();
    let edit = runtime::EditTool::new(
        root,
        room.clone(),
        kernel::WriteDomain::new(vec![room]).unwrap(),
        runtime::EditDesk {
            policy: plan.run_policy.reader(),
            seen: runtime::ReadStamps::default(),
            locks: runtime::PathLocks::default(),
        },
    )
    .unwrap();
    let mut args = serde_json::Map::new();
    for (key, value) in [
        ("file_path", "lab/room1/kept.md".to_owned()),
        ("old_string", "own".to_owned()),
        ("new_string", "changed".to_owned()),
    ] {
        args.insert(key.to_owned(), serde_json::Value::String(value));
    }
    let editing = ToolCall {
        id: "t-1".to_owned(),
        name: ToolName::parse("edit").unwrap(),
        args: Payload::new(args).unwrap(),
    };
    let mut ledger = RecordingLedger::new();
    let mut model = ScriptedModel {
        seen: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        waves: vec![vec![editing]],
    };
    let mut now = counter();
    let tighter = kernel::RunPolicy {
        write: kernel::WriteLimit::Create,
        ..kernel::RunPolicy::of(kernel::Mode::Work)
    };
    let mut interrupt = |point: SafePoint| match point {
        SafePoint::BeforeCall { turn: 0 } => Interrupt::Policy { policy: tighter },
        _ => Interrupt::None,
    };
    let mut invoke = |call: &ToolCall, _: TimeMs| kernel::Tool::invoke(&edit, call);
    let mut hooks = RunHooks {
        now: &mut now,
        monotonic_us: &mut || 0,
        interrupt: &mut interrupt,
        checkpoint: None,
        writes: &|_: &kernel::ToolCall| kernel::Writes::Domain,
        invoke: &mut invoke,
        wait: &mut |_: TimeMs| runtime::NextCall::Allowed,
        deltas: None,
    };

    drive(plan, &mut ledger, &mut model, &mut hooks, &handoff()).unwrap();

    assert_eq!(
        std::fs::read_to_string(&kept).unwrap(),
        "the User's own
",
        "the wave after the change is judged under create, which changes no file"
    );
}
