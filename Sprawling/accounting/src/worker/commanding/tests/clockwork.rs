// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::float_arithmetic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use crate::worker::CommandDesk;
use crate::worker::desk::DeskWait;
use crate::worker::fixture::*;
use crate::worker::*;

#[test]
fn a_scheduled_job_starts_by_itself_and_only_once_per_firing() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    std::fs::write(
        city::schedule_path(dir.path()),
        "[[job]]\nname = \"sweep\"\naddr = \"lab/room1\"\n\
         task = \"sweep the roadmap\"\ngoal = \"every row has a status\"\n\
         every = \"15m\"\n",
    )
    .unwrap();
    let (base_url, _provider) = fake_openai(&["m-local"], vec![completion("done", None)]);
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();

    let minute = 60_000;
    worker.last_tick = kernel::TimeMs::new(14 * minute);
    assert_eq!(worker.tick(kernel::TimeMs::new(15 * minute)).unwrap(), 1);
    assert_eq!(
        worker.tick(kernel::TimeMs::new(16 * minute)).unwrap(),
        0,
        "a firing already served does not come round again inside its period"
    );
    assert_eq!(
        worker.tick(kernel::TimeMs::new(90 * minute)).unwrap(),
        1,
        "an hour of downtime owes one run, not four"
    );

    worker.land_the_rest().unwrap();

    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let started = verified
        .raw_lines()
        .iter()
        .filter_map(|line| serde_json::from_slice::<serde_json::Value>(line).ok())
        .filter(|value| value["kind"] == "run_started")
        .count();
    assert_eq!(started, 2, "two firings, two runs, and both in the history");
}
#[test]
fn a_repeat_of_a_command_already_underway_is_not_a_second_piece_of_work() {
    let desk = CommandDesk::default();
    let asked = || wire::Command::Dispatch {
        addr: Address::parse("lab/room1").unwrap(),
        task: "read the plan".to_owned(),
        goal: "one answer".to_owned(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"lab/room1|read the plan"),
        session: None,
        resume: None,
        images: Vec::new(),
        effort: None,
        model: None,
    };

    desk.post(asked(), wire::Reply::nowhere());
    desk.post(asked(), wire::Reply::nowhere());
    let carrying = desk.next(|_| false);
    assert!(
        matches!(carrying, DeskWait::Command(..)),
        "the first ask is taken off the desk"
    );
    assert!(
        matches!(desk.next(|_| false), DeskWait::Idle),
        "a second frame of the same ask is a second bill, not a second piece of work"
    );

    desk.post(asked(), wire::Reply::nowhere());
    assert!(
        matches!(desk.next(|_| false), DeskWait::Idle),
        "the ask is still being carried out; a repeat adds nothing"
    );

    drop(carrying);
    desk.post(asked(), wire::Reply::nowhere());
    assert!(
        matches!(desk.next(|_| false), DeskWait::Command(..)),
        "the same work asked for again after it finished is work"
    );
}
