// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::{Arc, Mutex};

use kernel::{Tool, ToolCall, ToolName};

use super::*;
use crate::signal_tool::SignalTool;

pub(super) type Posted = Arc<Mutex<Vec<SignalEffect>>>;

fn desk(room: &str, reach: &str) -> Arc<Mutex<SignalDesk>> {
    desk_posting(room, reach).0
}

fn desk_posting(room: &str, reach: &str) -> (Arc<Mutex<SignalDesk>>, Posted, Mailslot) {
    let posted = Posted::default();
    let slot = Mailslot::default();
    let into = Arc::clone(&posted);
    let desk = SignalDesk::new(
        RunId::CITY,
        Address::parse(room).unwrap(),
        "potter@lab.1".to_owned(),
        Address::parse(reach).unwrap(),
        TimeMs::new(1_700_000_000_000),
        RoomMail {
            inbox: Inbox::new(64, 4),
            slot: slot.clone(),
            post: Post::new(move |line| {
                into.lock().unwrap().push(line.clone());
                Ok(())
            }),
        },
    );
    (Arc::new(Mutex::new(desk)), posted, slot)
}

fn call(args: Value) -> ToolCall {
    ToolCall {
        id: "tu_1".to_owned(),
        name: ToolName::parse("signal").unwrap(),
        args: Payload::new(args.as_object().unwrap().clone()).unwrap(),
    }
}

#[test]
fn a_signal_addressed_outside_the_building_is_refused_with_somewhere_to_go() {
    let (shared, posted, _) = desk_posting("lab/room1", "lab");
    let tool = SignalTool::new(Arc::clone(&shared)).unwrap();
    let refusal = tool
        .invoke(&call(serde_json::json!({
            "action": "send",
            "to": "mill/room1",
            "text": "hello",
        })))
        .unwrap_err();
    assert_eq!(refusal.code(), &AxCode::CrossBuildingDenied);
    assert!(
        refusal.recovery().contains("lab"),
        "the third part of a refusal names where the caller may go instead"
    );
    assert!(
        posted.lock().unwrap().is_empty(),
        "a refused send leaves nothing behind"
    );
}

#[test]
fn an_unreadable_steer_is_refused_and_still_recorded_as_consumed() {
    let (shared, posted, _) = desk_posting("lab/room1", "lab");
    let mut body = Map::new();
    body.insert("text".to_owned(), Value::String(String::new()));
    let signal = Signal::new(
        SignalId::parse("s1").unwrap(),
        SignalKind::Steer,
        "mason@lab.2".to_owned(),
        Address::parse("lab/room1").unwrap(),
        Version::FIRST,
        Payload::new(body).unwrap(),
        TimeMs::new(10),
    )
    .unwrap();
    shared.lock().unwrap().inbox.deliver(&signal).unwrap();

    let mut borrowed = shared.lock().unwrap();
    assert_eq!(borrowed.pending(), 1, "the steer is waiting to be taken");
    let taken = borrowed.take_steer();
    assert!(
        taken.is_err(),
        "a steer with no words is not one the run can read"
    );
    assert_eq!(borrowed.pending(), 0, "taking it left the queue");
    let effects = posted.lock().unwrap().clone();
    assert_eq!(
        effects.len(),
        1,
        "the consumption is what the ledger records"
    );
    match &effects[0] {
        SignalEffect::Consumed { signal, by } => {
            assert_eq!(signal.id().as_str(), "s1");
            assert_eq!(by, "potter@lab.1");
        }
        other @ (SignalEffect::Enqueued(_)
        | SignalEffect::WaitStarted(_)
        | SignalEffect::WaitEnded(_)) => panic!("taking a signal consumes it, not {other:?}"),
    }
}

pub(super) fn steer(id: &str, words: &str) -> Signal {
    let mut body = Map::new();
    body.insert("text".to_owned(), Value::String(words.to_owned()));
    Signal::new(
        SignalId::parse(id).unwrap(),
        SignalKind::Steer,
        "mason@lab.2".to_owned(),
        Address::parse("lab/room1").unwrap(),
        Version::FIRST,
        Payload::new(body).unwrap(),
        TimeMs::new(10),
    )
    .unwrap()
}

#[test]
fn the_tool_speaks_to_the_model_without_runs_of_spaces() {
    fn words(value: &Value, into: &mut Vec<String>) {
        match value {
            Value::String(text) => into.push(text.clone()),
            Value::Array(items) => items.iter().for_each(|item| words(item, into)),
            Value::Object(map) => map.values().for_each(|item| words(item, into)),
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }
    let tool = SignalTool::new(desk("lab/room1", "lab")).unwrap();
    let mut said = vec![tool.meta().disclosure.clone()];
    words(
        &Value::Object(tool.meta().params.as_map().clone()),
        &mut said,
    );
    let spaced: Vec<&String> = said.iter().filter(|text| text.contains("  ")).collect();
    assert!(spaced.is_empty(), "{spaced:?}");
}
