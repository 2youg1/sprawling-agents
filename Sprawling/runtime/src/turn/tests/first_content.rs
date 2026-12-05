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

use super::super::*;
use super::helpers::*;
use kernel::{Increment, Increments};

struct Streaming;

impl Model for Streaming {
    fn call(&mut self, _req: &ModelRequest) -> Result<ModelReturn, AxError> {
        Ok(ModelReturn::bare(
            kernel::model::message_payload(&[ContentBlock::Text {
                text: "weighed".to_owned(),
            }])
            .unwrap(),
            Vec::new(),
        ))
    }

    fn call_streaming(
        &mut self,
        req: &ModelRequest,
        onto: Increments<'_>,
    ) -> Result<ModelReturn, AxError> {
        for piece in ["", "weighing it"] {
            onto(&Increment::Thought(piece.to_owned()));
        }
        self.call(req)
    }
}

fn ticking(lines: &mut HeldLines) -> Turn<'_, Assembling> {
    let ticks: &'static mut u64 = Box::leak(Box::new(0));
    let now: &'static mut dyn FnMut() -> Result<TimeMs, AxError> =
        Box::leak(Box::new(move || -> Result<TimeMs, AxError> {
            *ticks = ticks.saturating_add(10);
            Ok(TimeMs::new(*ticks))
        }));
    Turn::begin(lines, TimeMs::new(1), now)
}

#[test]
fn a_timed_turn_records_its_reply_in_microseconds_from_the_attempt() {
    let micros: &'static mut u64 = Box::leak(Box::new(1_000));
    let monotonic_us: &'static mut dyn FnMut() -> u64 = Box::leak(Box::new(move || {
        *micros = micros.saturating_add(250);
        *micros
    }));
    let mut ledger = TestLedger::new();
    let mut lines = lines();
    let turn = advance(
        ticking(&mut lines)
            .timed(monotonic_us)
            .assemble(
                Interrupt::None,
                &mut ledger,
                RunPrompt::new(&prefix(), &mut PromptRecord::default()),
                blank_conversation(),
                &[],
                &shape(),
            )
            .unwrap(),
    );
    let mut page = |_: &Increment| {};
    let turn = advance(
        turn.call(
            Interrupt::None,
            &mut ledger,
            &mut Streaming,
            &BuildingPolicy::default(),
            Generating::Watched(&mut page),
        )
        .unwrap(),
    );
    closed(turn, &mut ledger);
    lines.barrier(&mut ledger).unwrap();
    let returned: serde_json::Value = serde_json::from_slice(&ledger.lines[2]).unwrap();
    assert_eq!(
        (
            returned["t"].as_u64(),
            returned["data"]["first_us"].as_u64(),
            returned["data"]["took_us"].as_u64(),
        ),
        (Some(30), Some(250), Some(500))
    );
}
