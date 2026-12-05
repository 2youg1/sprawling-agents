// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde_json::{Map, Value};

use super::*;
use kernel::event::record::{SignalConsumed, SignalId, SignalKind};
use kernel::{Address, Payload, TimeMs, Version};

fn signal(id: &str, kind: SignalKind) -> Signal {
    let mut body = Map::new();
    body.insert("text".to_owned(), Value::String(format!("body of {id}")));
    Signal::new(
        SignalId::parse(id).unwrap(),
        kind,
        "lab/room1".to_owned(),
        Address::parse("lab/room2").unwrap(),
        Version::new(3),
        Payload::new(body).unwrap(),
        TimeMs::new(1_000),
    )
    .unwrap()
}

#[test]
fn a_consumption_that_does_not_read_is_a_refusal_rather_than_a_skip() {
    let sent = signal("s-9", SignalKind::Mention);
    let taken = sent
        .consumed_payload("lab/room2")
        .unwrap()
        .read::<SignalConsumed>()
        .unwrap();
    assert_eq!(taken.id.as_str(), "s-9");
    assert_eq!(taken.by, "lab/room2");
    assert!(Payload::empty().read::<SignalConsumed>().is_err());
}
