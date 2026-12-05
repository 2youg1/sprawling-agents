// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde_json::{Map, Value};

use super::*;
use crate::event::Payload;

fn read_result() -> Payload {
    let mut out = Map::new();
    out.insert("text".to_owned(), Value::String("one line".to_owned()));
    out.insert("lines".to_owned(), Value::Number(1u64.into()));
    Payload::new(out).unwrap()
}

#[test]
fn a_result_line_carries_its_microseconds_and_an_older_line_reads_without_them() {
    let timed = ToolResult {
        tool_use_id: "call_3".to_owned(),
        name: ToolName::parse("read").unwrap(),
        answer: ToolAnswer::Answered {
            result: read_result(),
        },
        took_us: Some(420),
        rendered: None,
        shown_bytes: None,
        attachments: Vec::new(),
    };
    let typed = Payload::of(&timed).unwrap();
    assert_eq!(typed.as_map().get("took_us"), Some(&Value::from(420u64)));
    assert_eq!(typed.read::<ToolResult>().unwrap(), timed);

    let mut older = typed.as_map().clone();
    older.remove("took_us");
    let read = Payload::new(older).unwrap().read::<ToolResult>().unwrap();
    assert_eq!(
        read,
        ToolResult {
            took_us: None,
            ..timed
        }
    );
}
