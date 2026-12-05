// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{ContentBlock, Payload};

use super::Exchange;

fn text(of: &str) -> ContentBlock {
    ContentBlock::Text {
        text: of.to_owned(),
    }
}

fn result(of: &str) -> ContentBlock {
    result_id("call-1", of)
}

fn result_id(id: &str, of: &str) -> ContentBlock {
    ContentBlock::ToolResult {
        tool_use_id: id.to_owned(),
        content: of.to_owned(),
        is_error: false,
        attachments: Vec::new(),
    }
}

fn prose(len: usize) -> String {
    let unit = "lorem ipsum dolor sit amet ";
    let mut out = unit.repeat(len / unit.len() + 1);
    out.truncate(len);
    out
}

fn printed(note: usize) -> String {
    let payload = Payload::of(&serde_json::json!({ "note": prose(note) })).unwrap();
    serde_json::to_string(&payload).unwrap()
}

#[test]
fn an_over_budget_reply_is_shortened_and_a_structured_result_stays_whole() {
    let reply = prose(60_000);
    let answer = printed(40_000);
    let mut exchange = Exchange::new();
    exchange.push_assistant(vec![text(&reply)]);
    exchange.push_result(result(&answer));
    exchange.compact().unwrap();
    let compacted = match &exchange.assistant()[0] {
        ContentBlock::Text { text } => text.clone(),
        other => panic!("expected a text block, got {other:?}"),
    };
    assert!(!compacted.is_empty());
    assert!(compacted.len() < reply.len(), "the reply was shortened");
    match &exchange.results()[0] {
        ContentBlock::ToolResult { content, .. } => assert_eq!(content, &answer),
        other => panic!("expected a tool_result block, got {other:?}"),
    }
}
