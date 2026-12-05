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

use super::turns;
use wire::TimeMs;
use wire::{B3Hash, EventDraft, EventKind, EventRecord, Payload, RunId, Seq};

fn record(seq: u64, kind: EventKind, data: serde_json::Value) -> EventRecord {
    let map = data.as_object().expect("a payload is an object").clone();
    EventRecord::from_draft(
        EventDraft {
            run: RunId::from_bytes([7u8; 16]),
            t: TimeMs::new(seq),
            who: "lab/parser".to_owned(),
            addr: None,
            kind,
            data: Payload::new(map).expect("a payload"),
            ig: false,
        },
        Seq::new(seq),
        B3Hash::digest(b"prev"),
    )
}

fn at_version_one(line: &EventRecord) -> EventRecord {
    let written = String::from_utf8(line.canonical_line().unwrap()).unwrap();
    let older = written.replacen("\"v\":2,", "\"v\":1,", 1);
    EventRecord::parse_line(older.as_bytes()).unwrap()
}

fn asked(seq: u64) -> EventRecord {
    record(seq, EventKind::ModelCalled, serde_json::json!({}))
}

fn returned(seq: u64, first_at: Option<u64>) -> EventRecord {
    let mut data = serde_json::json!({ "message": { "content": [] }, "calls": 0 });
    if let Some(at) = first_at {
        data["first_at"] = serde_json::json!(at);
    }
    record(seq, EventKind::ModelReturned, data)
}

#[test]
fn a_turn_reports_when_its_reply_returned() {
    let folded = turns(&[asked(1), returned(4, Some(2))]);
    assert_eq!(folded[0].returned, Some(TimeMs::new(4)));
    let older = [
        at_version_one(&asked(1)),
        at_version_one(&returned(4, Some(2))),
    ];
    assert_eq!(
        turns(&older)[0].returned,
        None,
        "a version-one reply carries its turn's stamp, not when it returned"
    );
}
