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
use crate::conversation::{Opening, Speaker};

#[test]
fn a_steer_after_results_on_a_sent_message_joins_them() {
    let mut conversation = Conversation::new();
    conversation.push_task_lines(("find it", "found"), Opening::FromJob, "the User", &[]);
    conversation.mark_sent();
    conversation.push_assistant(Vec::new());
    let result = ContentBlock::ToolResult {
        tool_use_id: "call-1".to_owned(),
        content: "{}".to_owned(),
        is_error: false,
        attachments: Vec::new(),
    };
    conversation.push_tool_results(vec![result.clone()]);
    conversation.push_steer(&Speaker::Person, "narrow the search", &[]);
    let tail: Vec<&ContentBlock> = conversation
        .messages()
        .iter()
        .flat_map(|message| message.content.iter())
        .skip(1)
        .collect();
    assert_eq!(
        tail,
        [
            &result,
            &ContentBlock::Text {
                text: "user: narrow the search".to_owned()
            }
        ]
    );
}
