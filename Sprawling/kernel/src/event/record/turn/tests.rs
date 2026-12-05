// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde_json::{Map, Value, json};

use super::*;
use crate::event::Payload;

fn hand_written_returned(
    message: &Payload,
    usage: Option<ModelUsage>,
    stop: Option<StopReason>,
    billed: Option<UsdMicros>,
) -> Payload {
    let mut returned = Map::new();
    returned.insert("message".to_owned(), serde_json::to_value(message).unwrap());
    returned.insert("calls".to_owned(), Value::Number(2u64.into()));
    if let Some(usage) = &usage {
        returned.insert("usage".to_owned(), serde_json::to_value(usage).unwrap());
    }
    if let Some(stop) = &stop {
        returned.insert("stop".to_owned(), serde_json::to_value(stop).unwrap());
    }
    if let Some(billed) = billed {
        returned.insert(
            "billed_usd_micros".to_owned(),
            Value::Number(billed.get().into()),
        );
    }
    Payload::new(returned).unwrap()
}

fn assistant_message() -> Payload {
    let mut map = Map::new();
    map.insert("role".to_owned(), Value::String("assistant".to_owned()));
    map.insert(
        "content".to_owned(),
        json!([{ "kind": "text", "text": "reading the file now" }]),
    );
    Payload::new(map).unwrap()
}

#[test]
fn a_reply_line_carries_its_microseconds_and_an_older_line_reads_without_them() {
    let message = assistant_message();
    let timed = ModelReturned {
        message: message.clone(),
        calls: 2,
        usage: None,
        stop: None,
        billed_usd_micros: None,
        first_at: None,
        first_us: Some(180_250),
        took_us: Some(2_400_125),
    };
    let typed = Payload::of(&timed).unwrap();
    assert_eq!(typed.as_map().get("first_us"), Some(&json!(180_250)));
    assert_eq!(typed.as_map().get("took_us"), Some(&json!(2_400_125)));
    assert_eq!(typed.read::<ModelReturned>().unwrap(), timed);

    let older = hand_written_returned(&message, None, None, None);
    assert_eq!(
        older.read::<ModelReturned>().unwrap(),
        ModelReturned {
            first_us: None,
            took_us: None,
            ..timed
        }
    );
}
