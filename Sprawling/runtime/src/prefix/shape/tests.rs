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

use kernel::{ContentBlock, Role};

use super::*;

fn message(role: Role, text: &str) -> ChatMessage {
    ChatMessage {
        role,
        content: vec![ContentBlock::Text {
            text: text.to_owned(),
        }],
    }
}

fn tool_results(text: &str) -> ChatMessage {
    ChatMessage {
        role: Role::User,
        content: vec![ContentBlock::ToolResult {
            tool_use_id: "tu_1".to_owned(),
            content: text.to_owned(),
            is_error: false,
            attachments: Vec::new(),
        }],
    }
}

fn prefix() -> FrozenPrefix {
    FrozenPrefix::assemble(
        super::super::FrozenSegment::new(SegmentSlot::City, b"city".to_vec()),
        super::super::FrozenSegment::new(SegmentSlot::Building, b"building".to_vec()),
        super::super::FrozenSegment::new(SegmentSlot::Resident, b"resident".to_vec()),
        super::super::FrozenSegment::new(SegmentSlot::Run, b"run".to_vec()),
    )
    .unwrap()
}

fn shape(messages: &[ChatMessage]) -> PromptShape {
    PromptShape::of(&prefix(), &[], messages).unwrap()
}

fn tool() -> ToolDef {
    ToolDef {
        name: kernel::ToolName::parse("exec").unwrap(),
        description: "run a command".to_owned(),
        input_schema: kernel::Payload::empty(),
    }
}

fn records(
    messages: &[ChatMessage],
    tools: &[ToolDef],
    baseline: Option<&PromptShape>,
) -> (serde_json::Value, serde_json::Value) {
    let prefix = prefix();
    let assembled = serde_json::to_value(
        prefix
            .prompt_payload(&crate::prefix::BreakpointPlan::for_conversation(&[]))
            .unwrap(),
    )
    .unwrap();
    let shape = PromptShape::of(&prefix, tools, messages).unwrap();
    let compared =
        serde_json::to_value(shape.recorded(shape.attribute(baseline)).unwrap()).unwrap();
    (assembled, compared)
}

#[test]
fn a_replay_rebuilds_the_same_shape_and_re_derives_the_attribution() {
    let first_messages = [message(Role::User, "Task: dig")];
    let later_messages = [message(Role::User, "Task: dig"), tool_results("ok")];
    let first = shape(&first_messages);
    let later = PromptShape::of(&prefix(), &[tool()], &later_messages).unwrap();

    let (first_assembled, first_compared) = records(&first_messages, &[], None);
    let (later_assembled, later_compared) = records(&later_messages, &[tool()], Some(&first));

    let recorded = PromptShapeCompared::deserialize(&later_compared).unwrap();
    let rebuilt = PromptShape::from_parts(
        segment_parts_of(&later_assembled).unwrap(),
        recorded.tools,
        recorded.run,
    );
    assert_eq!(rebuilt, later, "the records rebuild the same shape");

    assert!(crate::replay::rebuild_shape(None, &first_assembled, &first_compared).is_ok());
    assert!(
        crate::replay::rebuild_shape(
            Some((&first_assembled, &first_compared)),
            &later_assembled,
            &later_compared
        )
        .is_ok()
    );
}
