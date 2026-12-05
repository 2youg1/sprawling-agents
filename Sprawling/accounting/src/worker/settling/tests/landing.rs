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

use crate::worker::fixture::*;
use crate::worker::*;

fn speaking_signal(id: &str, room: &Address) -> collab::Signal {
    collab::Signal::new(
        kernel::event::record::SignalId::parse(id).unwrap(),
        kernel::event::record::SignalKind::Mention,
        "ito".to_owned(),
        room.clone(),
        kernel::Version::new(1),
        kernel::Payload::empty(),
        crate::Clock::now(&crate::worker::fixture::WallClock).unwrap(),
    )
    .unwrap()
}

#[test]
fn a_half_settled_landing_leaves_no_torn_city() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    city::create_building(
        dir.path(),
        &Address::parse("market").unwrap(),
        city::BuildingTemplate::Minimal,
    )
    .unwrap();
    for who in ["ito", "hana"] {
        let room = dir.path().join("market").join(who);
        std::fs::create_dir_all(&room).unwrap();
        std::fs::write(
            room.join(city::URBANITE_FILE),
            format!(
                "# URBANITE.md

Trades in the market as {who}.
"
            ),
        )
        .unwrap();
    }
    let (base_url, _provider) = fake_openai(&["m-local"], vec![completion("done", None)]);
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    let room = Address::parse("market/hana").unwrap();
    worker.collaborating.rooms = crate::worker::RoomQueues::folded(
        std::collections::BTreeMap::from([(room.clone(), collab::Inbox::new(1, 1))]),
    );
    let knocks_mark = worker.doorstep.knocks.len();
    let at = Assignment {
        addr: Address::parse("market/ito").unwrap(),
        parent: None,
        succession: None,
        session: None,
        resume: None,
        pictures: Vec::new(),
        effort: None,
        difficulty: None,
        model: None,
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        taint: kernel::TaintSet::empty(),
        dispatched_by: kernel::event::Who::Person,
        origin: None,
    };
    let effects = vec![
        collab::SignalEffect::Enqueued(speaking_signal("s-1", &room)),
        collab::SignalEffect::Enqueued(speaking_signal("s-2", &room)),
        collab::SignalEffect::Enqueued(speaking_signal("s-3", &room)),
    ];
    let landing =
        effect::Landing::signals(effects, &Address::parse("market/ito").unwrap(), "ito").unwrap();
    let err = worker
        .settle(&at, RunId::CITY, landing, &KnockChain::default())
        .unwrap_err();
    assert_eq!(err.code(), &kernel::AxCode::BackpressureShed);
    assert_eq!(
        worker.doorstep.knocks.len(),
        knocks_mark,
        "knocks pushed by landed signals are cut back on failure"
    );
    assert_eq!(
        worker.collaborating.rooms.pending(&room),
        1,
        "only the first signal landed in the queue"
    );
}
