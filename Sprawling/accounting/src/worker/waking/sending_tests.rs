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

use super::super::*;
use super::tests::{move_in, runs_started};
use crate::worker::fixture::*;

#[test]
fn a_knock_at_a_room_somebody_is_working_in_waits_for_them_to_leave() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    move_in(dir.path(), "market/hana");
    let (base_url, _provider) = fake_openai(&["m-local"], vec![completion("answered", None)]);
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    let hana = Address::parse("market/hana").unwrap();
    let working = RunId::from_bytes([7u8; 16]);
    let lent = worker.collaborating.rooms.lend(&hana, working);
    worker
        .collaborating
        .rooms
        .deliver(
            &collab::Signal::new(
                kernel::event::record::SignalId::parse("s-1").unwrap(),
                kernel::event::record::SignalKind::Mention,
                "market/ito".to_owned(),
                hana.clone(),
                kernel::Version::new(1),
                kernel::Payload::empty(),
                kernel::TimeMs::new(1),
            )
            .unwrap(),
        )
        .unwrap();
    worker.doorstep.knocks.push(Knock {
        addr: hana.clone(),
        from: "market/ito".to_owned(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        chain: KnockChain::default(),
    });
    worker.answer_knocks();
    worker.land_the_rest().unwrap();
    assert_eq!(
        runs_started(&report.ledger_dir),
        Vec::<String>::new(),
        "nobody is woken in a room somebody is already working in"
    );
    worker.vacate(&hana, working, lent.inbox).unwrap();
    worker.answer_knocks();
    worker.land_the_rest().unwrap();
    let started = runs_started(&report.ledger_dir);
    assert_eq!(
        started.len(),
        1,
        "the knock goes out once the room is empty: {started:?}"
    );
    assert!(started[0].contains("market/hana"), "{}", started[0]);
}
