// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn each_result_line_is_rebuilt_by_the_renderer_it_names() {
    let read = serde_json::json!({ "path": "lab/a.md", "bytes": 3, "text": "hi\n" });
    let rebuilt = |rendered: Option<kernel::event::record::Rendering>| {
        let mut drafts = mother_drafts();
        drafts[3] = line(
            EventKind::ToolResult,
            Payload::of(&ToolResult {
                tool_use_id: "tu_1".to_owned(),
                name: kernel::ToolName::parse("read").unwrap(),
                answer: ToolAnswer::Answered {
                    result: Payload::of(&read).unwrap(),
                },
                took_us: None,
                rendered,
                shown_bytes: None,
                attachments: Vec::new(),
            })
            .unwrap(),
        );
        let inherited = verified(drafts).inherited(Seq::new(3)).unwrap();
        match &inherited.messages[2].content[0] {
            ContentBlock::ToolResult { content, .. } => content.clone(),
            other => panic!("expected the result, got {other:?}"),
        }
    };
    assert_eq!(
        rebuilt(None),
        r#"{"bytes":3,"path":"lab/a.md","text":"hi\n"}"#
    );
    assert_eq!(
        rebuilt(Some(kernel::event::record::Rendering::V2)),
        "lab/a.md lines 0-0 of 1\n0|hi\n"
    );
}
