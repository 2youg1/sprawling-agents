// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::wildcard_enum_match_arm,
    reason = "test code"
)]

use super::super::*;
use super::helpers::*;
use crate::compaction::Exchange;
use kernel::ToolOutcome;

struct VerboseModel {
    text: String,
    calls: Vec<ToolCall>,
}

impl Model for VerboseModel {
    fn call(&mut self, _req: &ModelRequest) -> Result<ModelReturn, AxError> {
        Ok(ModelReturn::bare(
            kernel::model::message_payload(&[ContentBlock::Text {
                text: self.text.clone(),
            }])?,
            std::mem::take(&mut self.calls),
        ))
    }
}

fn prose(len: usize) -> String {
    let unit = "lorem ipsum dolor sit amet ";
    let mut out = unit.repeat(len / unit.len() + 1);
    out.truncate(len);
    out
}

fn answer(note: usize) -> String {
    let payload = Payload::of(&serde_json::json!({ "note": prose(note) })).unwrap();
    serde_json::to_string(&payload).unwrap()
}

fn outcome(text: &str) -> ToolOutcome {
    ToolOutcome {
        result: Payload::of(&serde_json::json!({ "note": text })).unwrap(),
        attachments: Vec::new(),
    }
}

fn expected(reply: &str, answers: &[String]) -> Exchange {
    let mut exchange = Exchange::new();
    exchange.push_assistant(vec![ContentBlock::Text {
        text: reply.to_owned(),
    }]);
    for one in answers {
        exchange.push_result(ContentBlock::ToolResult {
            tool_use_id: "call-1".to_owned(),
            content: one.clone(),
            is_error: false,
            attachments: Vec::new(),
        });
    }
    exchange.compact().unwrap();
    exchange
}

fn assistant_text(blocks: &[ContentBlock]) -> String {
    match &blocks[0] {
        ContentBlock::Text { text } => text.clone(),
        other => panic!("expected a text block, got {other:?}"),
    }
}

#[test]
fn a_threshold_crossed_mid_wave_compacts_once_over_the_whole_exchange() {
    let reply = prose(25_000);
    let first = answer(20_000);
    let second = answer(20_000);
    let mut ledger = TestLedger::new();
    let mut model = VerboseModel {
        text: reply.clone(),
        calls: vec![
            ToolCall {
                id: "call-1".to_owned(),
                name: kernel::ToolName::parse("probe").unwrap(),
                args: Payload::empty(),
            },
            ToolCall {
                id: "call-2".to_owned(),
                name: kernel::ToolName::parse("probe").unwrap(),
                args: Payload::empty(),
            },
        ],
    };
    let answers = [first.clone(), second.clone()];
    let mut conversation = Conversation::new();
    conversation.push_task_lines(
        ("cross mid-wave", "one over-budget wave"),
        crate::conversation::Opening::FromJob,
        "the User",
        &[],
    );
    let turn = opened::<1>();
    let turn = advance(
        turn.assemble(
            Interrupt::None,
            &mut ledger,
            RunPrompt::new(&prefix(), &mut PromptRecord::default()),
            &conversation,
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
    let mut seen = 0usize;
    let turn = advance(
        turn.execute_concurrent(
            Interrupt::None,
            &mut ledger,
            &mut |_call: &ToolCall, _: TimeMs| {
                seen += 1;
                Ok(outcome(&prose(20_000)))
            },
            &mut |_| Interrupt::None,
        )
        .unwrap(),
    );
    assert_eq!(seen, 2);
    let PhaseOutcome::Advanced(report) = turn.record(Interrupt::None, &mut ledger).unwrap() else {
        panic!("the boundary was not interrupted");
    };

    let whole = assistant_text(expected(&reply, &answers).assistant());
    let half_landed = assistant_text(expected(&reply, &answers[..1]).assistant());
    assert_ne!(whole, half_landed, "the two groupings disagree");
    assert_eq!(assistant_text(report.assistant()), whole);
}
