// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::super::local_time;
use super::super::stream::Room;
use super::helpers::room;
use crate::part::Verdict;
use crate::scene::{Entry, TimeOfDay};
use kernel::{B3Hash, EventDraft, EventKind, EventRecord, Payload, RunId, Seq, TimeMs};

fn record(seconds: u64, kind: EventKind, data: serde_json::Value) -> EventRecord {
    let map = data.as_object().unwrap().clone();
    let started = kind == EventKind::RunStarted;
    EventRecord::from_draft(
        EventDraft {
            run: RunId::from_bytes([7u8; 16]),
            t: TimeMs::new((3_600 + seconds) * 1_000),
            who: if started { "city" } else { "lab/room1" }.to_owned(),
            addr: started.then(room),
            kind,
            data: Payload::new(map).unwrap(),
            ig: false,
        },
        Seq::new(seconds + 1),
        B3Hash::digest(b"prev"),
    )
}

fn at(seconds: u32) -> Option<TimeOfDay> {
    TimeOfDay::from_seconds(3_600 + seconds)
}

fn read(room_state: &mut Room, records: &[EventRecord]) -> Vec<Entry> {
    records
        .iter()
        .flat_map(|record| room_state.read(record, &room(), local_time::utc))
        .collect()
}

#[test]
fn a_request_waits_live_and_reaches_the_transcript_when_answered() {
    let mut seen = Room::default();
    let asked = record(
        0,
        EventKind::ApprovalRequested,
        serde_json::json!({ "id": "q1", "actor": "lab/room1", "action_desc": "exec  rm -rf target",
            "artifact": "file:lab/room1@0123456789abcdef0123456789abcdef01234567",
            "cluster_key": { "class": "question", "detail": "ask the person" },
            "created": 0, "tainted": false }),
    );
    let answered = record(
        5,
        EventKind::ApprovalResolved,
        serde_json::json!({ "id": "q1", "verdict": "deny",
            "cluster": { "class": "question", "detail": "ask the person" } }),
    );
    assert_eq!(read(&mut seen, std::slice::from_ref(&asked)), Vec::new());
    assert_eq!(seen.waiting.len(), 1, "{asked:?}");
    assert_eq!(
        read(&mut seen, &[answered]),
        vec![Entry::Resolved {
            at: at(5),
            verdict: Verdict::Denied,
            what: "exec  rm -rf target".to_owned(),
        }]
    );
    assert!(seen.waiting.is_empty());
}
