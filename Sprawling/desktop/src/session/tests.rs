// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(windows)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use super::*;

const OPENING: &str = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":\
     {\"protocolVersion\":\"2025-06-18\",\"capabilities\":{},\"clientInfo\":\
     {\"name\":\"sprawling\",\"version\":\"0.0.5\"}}}";
const READY: &str = "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\",\"params\":{}}";

fn opened(scope: &str) -> Server {
    let mut server = Server::new(Scope::parse(scope));
    server.answer(OPENING).expect("initialize is answered");
    assert!(server.answer(READY).is_none());
    server
}

fn answer(server: &mut Server, method: &str, params: Value) -> Value {
    let line = json!({ "jsonrpc": "2.0", "id": 9, "method": method, "params": params });
    let raw = server
        .answer(&line.to_string())
        .expect("a request with an id is answered");
    serde_json::from_str(&raw).expect("the answer is one JSON object")
}

#[test]
fn listing_windows_reaches_this_desktop_rather_than_a_refusal() {
    let mut server = opened("windows = [\"*\"]\n");
    let answered = answer(
        &mut server,
        "tools/call",
        json!({ "name": "desktop.windows" }),
    );
    let content = answered["result"]["content"]
        .as_array()
        .unwrap_or_else(|| panic!("the answer is content blocks: {answered}"));
    assert_eq!(content.len(), 1, "{answered}");
    assert_eq!(content[0]["type"], "text", "{answered}");
    let facts: Value = serde_json::from_str(content[0]["text"].as_str().unwrap()).unwrap();
    assert!(
        facts["windows"].is_array(),
        "the listing is an array: {answered}"
    );
    assert!(
        answered["result"]["isError"].is_null(),
        "this build carries the desktop out: {answered}"
    );
}

#[test]
fn a_window_this_machine_does_not_have_is_refused_with_the_way_to_find_out() {
    let mut server = opened("windows = [\"*\"]\n");
    let answered = answer(
        &mut server,
        "tools/call",
        json!({
            "name": "desktop.act",
            "arguments": {
                "title": "no window on this machine is called this — sprawling test",
                "action": "click",
                "generation": 0,
            },
        }),
    );
    assert!(answered["error"].is_null(), "{answered}");
    assert_eq!(answered["result"]["isError"], true, "{answered}");
    let text = answered["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.starts_with("E_INVALID_ARGS"), "{answered}");
    assert!(text.contains("desktop.windows"), "{answered}");
}
