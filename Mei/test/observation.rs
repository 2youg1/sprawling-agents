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

mod support;

use serde_json::{Value, json};
use support::{run_resume, serve_with};

fn answer(text: &str) -> Value {
    json!({"stop_reason": "end_turn", "content": text})
}

#[test]
fn resume_preserves_legacy_history_and_media_blocks() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("legacy.jsonl");
    let media = json!([
        {"type": "text", "text": "inspect"},
        {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "aW1hZ2U="}},
        {"type": "audio", "source": {"type": "base64", "media_type": "audio/wav", "data": "YXVkaW8="}},
        {"type": "video", "source": {"type": "url", "url": "https://example.invalid/video"}}
    ]);
    let entries = vec![
        json!({"role": "user", "content": media}),
        json!({"role": "assistant", "content": [
            {"type": "tool_use", "name": "python", "id": "legacy", "input": {"code": "print('old')"}}
        ]}),
        json!({"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": "legacy", "content": "C:\\legacy\\output.txt"}
        ]}),
        json!({"role": "assistant", "content": "done"}),
    ];
    let mut logged = entries.clone();
    logged[1]["stop_reason"] = json!("tool_use");
    logged[3]["stop_reason"] = json!("end_turn");
    std::fs::write(
        &path,
        logged
            .iter()
            .map(|entry| format!("{entry}\n"))
            .collect::<String>(),
    )
    .unwrap();
    let (base, gateway) = serve_with(1, |_, _| answer("continued"));
    let output = run_resume(&base, "next", &path);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"continued");
    let requests = gateway.join().unwrap();
    let expected = json!([
        entries[0], entries[1], entries[2], entries[3],
        {"role": "user", "content": "next"}
    ]);
    assert_eq!(requests[0]["messages"], expected);
    assert_eq!(requests[0]["tools"][0]["name"], "python");
}
