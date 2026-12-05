// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde_json::Value;

use super::*;
use serde_json::json;

fn args(value: Value) -> Payload {
    Payload::new(
        value
            .as_object()
            .cloned()
            .unwrap_or_else(serde_json::Map::new),
    )
    .expect("test arguments carry no floats")
}

fn page() -> PageSnapshot {
    PageSnapshot::read(
        3,
        &json!([
            { "role": "button", "name": "Place order" },
            { "role": "textbox", "name": "Quantity" },
        ]),
    )
    .expect("the tree is the shape a snapshot reads")
}

fn context() -> ContextId {
    ContextId::parse("c1").expect("a literal id is well-formed")
}

#[test]
fn a_reference_the_model_invented_is_refused_before_it_reaches_the_page() {
    let mut session = Session::new();
    let verb = Verb::read(&args(json!({ "action": "measure", "refs": ["e1", "e9"] }))).unwrap();
    let err = verb
        .frames(&mut session, &context(), Some(&page()))
        .unwrap_err();
    assert_eq!(err.code(), &AxCode::InvalidArgs);
    let good = Verb::read(&args(json!({ "action": "measure", "refs": ["e2"] }))).unwrap();
    let frames = good
        .frames(&mut session, &context(), Some(&page()))
        .unwrap();
    let wire = frames[0].to_wire();
    assert!(wire.contains("getBoundingClientRect"), "{wire}");
    assert!(
        wire.contains("textbox"),
        "the second reference is the textbox, not the first button: {wire}"
    );
}

#[test]
fn a_script_answers_in_one_string_and_anything_else_is_refused() {
    let value =
        read_json(&json!({ "result": { "type": "string", "value": "[{\"role\":\"button\"}]" } }))
            .unwrap();
    assert_eq!(value, json!([{ "role": "button" }]));
    for wrong in [
        json!({}),
        json!({ "result": { "type": "number", "value": 3 } }),
        json!({ "result": { "type": "string", "value": "not json" } }),
    ] {
        assert_eq!(read_json(&wrong).unwrap_err().code(), &AxCode::WireMismatch);
    }
}

#[test]
fn a_fetch_is_one_frame_from_the_page_and_names_its_host() {
    let read = Verb::read(&args(
        json!({ "action": "fetch", "url": "https://api.example.test/v1/items?x=1" }),
    ));
    assert_eq!(
        read.as_ref()
            .ok()
            .map(Verb::destination)
            .and_then(Result::ok),
        Some(Some("api.example.test".to_owned()))
    );
    let mut session = Session::new();
    let frames = read
        .and_then(|verb| verb.frames(&mut session, &context(), None))
        .map(|frames| {
            frames
                .iter()
                .map(|frame| {
                    let expression = frame.params()["expression"].as_str().unwrap_or_default();
                    (frame.method().to_owned(), expression.to_owned())
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    assert_eq!(frames.len(), 1, "{frames:?}");
    let (method, text) = &frames[0];
    assert_eq!(method, "script.evaluate");
    for part in [
        "fetch(",
        "https://api.example.test/v1/items?x=1",
        "include",
        "manual",
        "DOMParser",
    ] {
        assert!(text.contains(part), "{part} is not in {text}");
    }

    for relative in ["/v1/items", "file:///etc/hosts", "data:text/plain,hi"] {
        let refused = Verb::read(&args(json!({ "action": "fetch", "url": relative })));
        assert_eq!(
            refused.err().map(|err| *err.code()),
            Some(AxCode::InvalidArgs),
            "{relative}"
        );
    }
}
