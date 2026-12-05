// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

mod recordings;

use browser::{Recording, SessionRequest};
use recordings::*;
use serde_json::{Map, json};

const ONE_RED_PIXEL: &str = concat!(
    "iVBORw0KGgoAAAAN",
    "SUhEUgAAAAEAAAAB",
    "CAYAAAAfFcSJAAAA",
    "DUlEQVR42mP8z8BQ",
    "DwAEhQGAhKmMIQAA",
    "AABJRU5ErkJggg=="
);

fn args(value: Value) -> Payload {
    Payload::new(value.as_object().cloned().unwrap_or_else(Map::new)).expect("no floats")
}

fn call(value: Value) -> ToolCall {
    ToolCall {
        id: "tu_1".to_owned(),
        name: ToolName::parse("browser").expect("a literal name"),
        args: args(value),
    }
}

fn string_result(text: &str) -> Value {
    json!({ "result": { "type": "string", "value": text } })
}

fn text(outcome: &ToolOutcome) -> String {
    serde_json::to_string(&outcome.result).expect("a payload serialises")
}

#[test]
fn one_conversation_replays_from_open_to_a_screenshot_that_is_evidence() {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let tool = tool(&dir.path().join("cas"));

    let opened = tool
        .invoke(&call(
            json!({ "action": "open", "url": "https://example.test/" }),
        ))
        .expect("the page opens");
    assert!(text(&opened).contains("https://example.test/"));

    let looked = tool
        .invoke(&call(json!({ "action": "snapshot" })))
        .expect("the page is looked at");
    let seen = text(&looked);
    assert!(seen.contains("e1 button"), "{seen}");
    assert!(
        seen.contains("\"generation\":1"),
        "a reference is a position in one snapshot: {seen}"
    );

    let acted = tool
        .invoke(&call(
            json!({ "action": "act", "generation": 1, "ref": "e1", "kind": "click" }),
        ))
        .expect("the button is clicked");
    assert!(!text(&acted).is_empty());

    let shot = tool
        .invoke(&call(json!({ "action": "screenshot" })))
        .expect("the page is photographed");
    let result = text(&shot);
    assert!(
        result.contains("cas:b3-"),
        "a screenshot is stored: {result}"
    );
    assert!(result.contains("\"width\":1"), "{result}");
    assert!(result.contains("\"height\":1"), "{result}");
    assert_eq!(
        shot.attachments.len(),
        1,
        "a picture a model cannot see is not evidence"
    );
    let picture = &shot.attachments[0];
    assert_eq!((picture.width, picture.height), (1, 1));
    assert_eq!(picture.media_type, kernel::ImageType::Png);
    let kernel::Locator::Cas { hash, .. } = &picture.locator else {
        panic!("a screenshot is stored by content, not by path");
    };
    let stored = Cas::open(&dir.path().join("cas"))
        .expect("the same store reopens")
        .get(hash)
        .expect("the bytes are in the store");
    assert_eq!(stored.len(), 70);
    let origins = Cas::open(&dir.path().join("cas"))
        .expect("the same store reopens")
        .origins(hash)
        .expect("the origins read");
    assert_eq!(origins, vec![origin()], "pinned for the run that took it");
}
