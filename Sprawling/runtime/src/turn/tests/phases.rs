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
use kernel::ToolOutcome;

#[test]
fn cancel_at_the_call_boundary_stops_before_any_model_bytes() {
    let mut ledger = TestLedger::new();
    let mut model = OneShotModel { calls: vec![] };
    let turn = opened::<1>();
    let turn = advance(
        turn.assemble(
            Interrupt::None,
            &mut ledger,
            RunPrompt::new(&prefix(), &mut PromptRecord::default()),
            blank_conversation(),
            &[],
            &shape(),
        )
        .unwrap(),
    );
    let outcome = turn
        .call(
            Interrupt::Cancel,
            &mut ledger,
            &mut model,
            &BuildingPolicy::default(),
            Generating::Unwatched,
        )
        .unwrap();
    match outcome {
        PhaseOutcome::Cancelled(cancelled) => {
            assert_eq!(
                cancelled.refs().last().unwrap().kind(),
                kernel::EventKind::CancelReceived
            );
        }
        PhaseOutcome::Advanced(_) => panic!("cancel must end the turn at the boundary"),
    }
    assert_eq!(ledger.kinds(), ["prompt_assembled", "cancel_received"]);
}

#[test]
fn steer_at_a_boundary_records_and_advances() {
    let mut ledger = TestLedger::new();
    let mut model = OneShotModel { calls: vec![] };
    let mut lines = lines();
    let turn = opened_on::<4>(&mut lines);
    let turn = advance(
        turn.assemble(
            Interrupt::Steer {
                pictures: Vec::new(),
                speaker: crate::conversation::Speaker::Person,
                text: "prefer the short route".to_owned(),
                request: None,
            },
            &mut ledger,
            RunPrompt::new(&prefix(), &mut PromptRecord::default()),
            blank_conversation(),
            &[],
            &shape(),
        )
        .unwrap(),
    );
    let turn = advance(
        turn.call(
            Interrupt::None,
            &mut ledger,
            &mut model,
            &BuildingPolicy::default(),
            Generating::Unwatched,
        )
        .unwrap(),
    );
    closed(turn, &mut ledger);
    lines.barrier(&mut ledger).unwrap();
    assert_eq!(
        ledger.kinds(),
        [
            "steer_received",
            "prompt_assembled",
            "model_called",
            "model_returned"
        ]
    );
    let steer: serde_json::Value = serde_json::from_slice(&ledger.lines[0]).unwrap();
    assert_eq!(steer["data"]["source"], "user");
    assert_eq!(steer["data"]["text"], "prefer the short route");
}

#[test]
fn a_wave_halted_between_two_calls_does_not_make_the_second() {
    let mut ledger = TestLedger::new();
    let second = ToolCall {
        id: "call-2".to_owned(),
        name: kernel::ToolName::parse("probe").unwrap(),
        args: Payload::empty(),
    };
    let mut model = OneShotModel {
        calls: vec![probe_call(), second],
    };
    let turn = opened::<9>();
    let turn = advance(
        turn.assemble(
            Interrupt::None,
            &mut ledger,
            RunPrompt::new(&prefix(), &mut PromptRecord::default()),
            blank_conversation(),
            &[],
            &shape(),
        )
        .unwrap(),
    );
    let turn = advance(
        turn.call(
            Interrupt::None,
            &mut ledger,
            &mut model,
            &BuildingPolicy::default(),
            Generating::Unwatched,
        )
        .unwrap(),
    );
    let mut invoked = 0u32;
    let outcome = turn
        .execute_concurrent(
            Interrupt::None,
            &mut ledger,
            &mut |_call: &ToolCall, _: TimeMs| {
                invoked += 1;
                Ok(ToolOutcome {
                    result: Payload::empty(),
                    attachments: Vec::new(),
                })
            },
            &mut |call| match call {
                0 => Interrupt::None,
                _ => Interrupt::Cancel,
            },
        )
        .unwrap();
    let PhaseOutcome::Cancelled(cancelled) = outcome else {
        panic!("a halted wave ends the turn");
    };
    assert_eq!(invoked, 1, "the second call was never made");
    assert!(
        !cancelled.refs().is_empty(),
        "the cancellation is on the ledger"
    );
    let kinds = ledger.kinds();
    assert_eq!(
        kinds.iter().filter(|kind| *kind == "tool_called").count(),
        1,
        "nothing was written down for work nothing did: {kinds:?}"
    );
    assert_eq!(
        kinds.last().map(String::as_str),
        Some("cancel_received"),
        "{kinds:?}"
    );
}
