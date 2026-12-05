// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(test)]

use super::super::fakes::{config, fake_provider, request};
use super::super::redemption::{Redemption, redemption, resolver};
use super::*;

fn seeing(count: u32) -> ModelRequest<'static> {
    let mut req = request();
    let mut content = Vec::new();
    for i in 0..count {
        let hex = format!("{i:02x}").repeat(32);
        content.push(kernel::ContentBlock::Image(kernel::ImageRef {
            locator: kernel::Locator::parse(&format!("cas:b3-{hex}")).unwrap(),
            media_type: kernel::ImageType::Png,
            width: 8,
            height: 8,
        }));
    }
    req.chat.messages.to_mut().push(kernel::ChatMessage {
        role: kernel::Role::User,
        content,
    });
    req
}

#[test]
fn a_success_round_trip_settles_and_maps_the_wave() {
    let body = serde_json::json!({
        "content": [
            { "type": "text", "text": "on it" },
            { "type": "tool_use", "id": "tu_9", "name": "exec", "input": {"cmd": "ls"} },
        ],
        "stop_reason": "tool_use",
        "usage": { "input_tokens": 1_000_000, "output_tokens": 0 },
    })
    .to_string();
    let (url, server) = fake_provider(vec![(200, body)], false);
    let mut endpoint = Endpoint::new(config(&url), redemption()).unwrap();
    let ret = endpoint.call(&request()).unwrap();
    assert_eq!(ret.calls.len(), 1);
    assert_eq!(ret.calls[0].id, "tu_9");
    assert_eq!(ret.billed_usd_micros, Some(UsdMicros::new(3_000_000)));
    assert_eq!(ret.stop, Some(kernel::StopReason::ToolUse));
    let seen = server.join().unwrap();

    assert!(seen[0].contains("x-api-key: sk-test-0123456789"));
    assert!(seen[0].contains("anthropic-version: 2023-06-01"));

    assert!(
        seen[0]
            .to_ascii_lowercase()
            .contains(concat!("user-agent: sprawling/", env!("CARGO_PKG_VERSION"))),
        "{}",
        seen[0]
    );
    assert!(seen[0].contains("\"user_id\":\"city\""));
    assert!(seen[0].contains("\"model\":\"provider-model\""));
}

#[test]
fn repeated_references_resolve_once_without_changing_their_wire_positions() {
    let reads = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counted = std::sync::Arc::clone(&reads);
    let endpoint = Endpoint::new(
        config("http://127.0.0.1:1/v1/messages"),
        Redemption::new(
            resolver(),
            std::sync::Arc::new(move |_at: &kernel::Locator| {
                counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(b"the-pixels".to_vec())
            }),
        ),
    )
    .unwrap();
    let mut repeated = seeing(1);
    let picture = repeated.chat.messages.to_mut()[0].content[0].clone();
    for _ in 1..5 {
        repeated.chat.messages.to_mut()[0]
            .content
            .push(picture.clone());
    }

    let wire = endpoint.wire_request(&repeated).unwrap();

    assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(wire.to_string().matches("\"type\":\"image\"").count(), 5);
}
