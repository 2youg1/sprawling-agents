// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::{Arc, Mutex};

use kernel::event::record::SignalKind;
use kernel::{Address, Payload, RunId, TimeMs, Tool, ToolCall, ToolName, Version};
use proptest::prelude::*;
use serde_json::{Value, json};

use super::*;
use crate::inbox::{Inbox, Mailslot, Signal};
use crate::signal_desk::{Post, RoomMail};
use crate::signal_tool::SignalTool;

type Posted = Arc<Mutex<Vec<SignalEffect>>>;

const START: u64 = 1_700_000_000_000;

struct Room {
    desk: Arc<Mutex<SignalDesk>>,
    tool: SignalTool,
    posted: Posted,
    slot: Mailslot,
}

fn room(addr: &str) -> Room {
    let posted = Posted::default();
    let slot = Mailslot::default();
    let into = Arc::clone(&posted);
    let desk = Arc::new(Mutex::new(SignalDesk::new(
        RunId::CITY,
        Address::parse(addr).unwrap(),
        addr.to_owned(),
        Address::parse("lab").unwrap(),
        TimeMs::new(START),
        RoomMail {
            inbox: Inbox::new(64, 4),
            slot: slot.clone(),
            post: Post::new(move |line| {
                into.lock().unwrap().push(line.clone());
                Ok(())
            }),
        },
    )));
    let tool = SignalTool::new(Arc::clone(&desk)).unwrap();
    Room {
        desk,
        tool,
        posted,
        slot,
    }
}

impl Room {
    fn send(&self, to: &str, text: &str, wait: bool) -> Value {
        let args = json!({ "action": "send", "to": to, "text": text, "wait": wait });
        let outcome = self
            .tool
            .invoke(&ToolCall {
                id: "tu_1".to_owned(),
                name: ToolName::parse("signal").unwrap(),
                args: Payload::new(args.as_object().unwrap().clone()).unwrap(),
            })
            .unwrap();
        Value::Object(outcome.result.as_map().clone())
    }

    fn turn(&self, now: u64) -> WaitTurn {
        self.desk
            .lock()
            .unwrap()
            .wait_out(TimeMs::new(now))
            .unwrap()
    }

    fn waits(&self) -> Vec<SignalEffect> {
        self.posted
            .lock()
            .unwrap()
            .iter()
            .filter(|line| {
                matches!(
                    line,
                    SignalEffect::WaitStarted(_) | SignalEffect::WaitEnded(_)
                )
            })
            .cloned()
            .collect()
    }
}

fn letter(from: &str, to: &str, n: u32) -> Signal {
    let mut payload = serde_json::Map::new();
    payload.insert("text".to_owned(), Value::String(format!("letter {n}")));
    Signal::new(
        kernel::event::record::SignalId::parse(&format!("other-s{n}")).unwrap(),
        SignalKind::Mention,
        from.to_owned(),
        Address::parse(to).unwrap(),
        Version::FIRST,
        Payload::new(payload).unwrap(),
        TimeMs::new(START),
    )
    .unwrap()
}

#[derive(Debug, Clone)]
enum Act {
    Send { wait: bool },
    Reply,
    Other,
    Tick { ms: u64 },
    Leave,
}

fn act() -> impl Strategy<Value = Act> {
    prop_oneof![
        any::<bool>().prop_map(|wait| Act::Send { wait }),
        Just(Act::Reply),
        Just(Act::Other),
        (1..=PATIENCE_MS / 3).prop_map(|ms| Act::Tick { ms }),
        Just(Act::Leave),
    ]
}

fn run_trace(acts: &[Act]) {
    let a = room("lab/a");
    let mut now = START;
    let mut letters = 0u32;
    let mut open_since: Option<u64> = None;
    for act in acts {
        match act {
            Act::Send { wait } => {
                let already = a.desk.lock().unwrap().waiting.is_some();
                if *wait && already {
                    continue;
                }
                a.send("lab/b", "hello", *wait);
                if *wait {
                    open_since = Some(now);
                }
            }
            Act::Reply => {
                letters += 1;
                a.slot
                    .drop_in(letter("lab/b", "lab/a", letters), 64)
                    .unwrap();
            }
            Act::Other => {
                letters += 1;
                a.slot
                    .drop_in(letter("lab/c", "lab/a", letters), 64)
                    .unwrap();
            }
            Act::Tick { ms } => now += ms,
            Act::Leave => {
                a.desk.lock().unwrap().wait_left().unwrap();
                open_since = None;
            }
        }
        let before = a.waits().len();
        let turn = a.turn(now);
        if let Some(SignalEffect::WaitStarted(started)) = a.waits().get(before) {
            let deadline = started.deadline_ms;
            assert!(
                deadline <= now + PATIENCE_MS,
                "wait_bounded: {deadline} > {now} + patience"
            );
        }
        match turn {
            WaitTurn::Replied(_) | WaitTurn::TimedOut { .. } | WaitTurn::Idle => open_since = None,
            WaitTurn::Waiting => {
                let since = open_since.unwrap();
                assert!(
                    now < since + PATIENCE_MS,
                    "waits_end: a wait open at {now}, started {since}"
                );
            }
        }
    }
}

proptest! {
    #[test]
    fn every_wait_is_bounded_and_ends(acts in proptest::collection::vec(act(), 0..40)) {
        run_trace(&acts);
    }
}
