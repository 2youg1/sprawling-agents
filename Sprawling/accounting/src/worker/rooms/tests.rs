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

use super::*;

fn room() -> Address {
    Address::parse("lab/room1").unwrap()
}

fn spoken(id: &str, to: &Address) -> collab::Signal {
    collab::Signal::new(
        kernel::event::record::SignalId::parse(id).unwrap(),
        kernel::event::record::SignalKind::Mention,
        "lab/room2".to_owned(),
        to.clone(),
        kernel::Version::new(1),
        kernel::Payload::empty(),
        kernel::TimeMs::new(1),
    )
    .unwrap()
}

#[test]
fn the_queue_comes_home_even_when_a_signal_that_waited_is_refused() {
    let at = room();

    let mut rooms = RoomQueues::folded(std::collections::BTreeMap::from([(
        at.clone(),
        collab::Inbox::new(1, 1),
    )]));
    let driving = RunId::from_bytes([3u8; 16]);
    let held = rooms.lend(&at, driving);
    rooms.deliver(&spoken("s-1", &at)).unwrap();
    rooms.deliver(&spoken("s-2", &at)).unwrap();

    let refused = rooms.give_back(&at, driving, held.inbox).unwrap_err();
    assert_eq!(refused.code(), &AxCode::BackpressureShed);
    assert_eq!(
        rooms.pending(&at),
        1,
        "the queue is home with what it could take"
    );
}
