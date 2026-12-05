// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use serde_json::json;

pub(crate) const ONE_RED_PIXEL: &str = concat!(
    "iVBORw0KGgoAAAAN",
    "SUhEUgAAAAEAAAAB",
    "CAYAAAAfFcSJAAAA",
    "DUlEQVR42mP8z8BQ",
    "DwAEhQGAhKmMIQAA",
    "AABJRU5ErkJggg=="
);

fn args(value: Value) -> Payload {
    Payload::new(
        value
            .as_object()
            .cloned()
            .unwrap_or_else(serde_json::Map::new),
    )
    .expect("test arguments carry no floats")
}

fn context() -> ContextId {
    ContextId::parse("c1").expect("a literal id is well-formed")
}

#[test]
fn a_clip_travels_whole_or_is_refused() {
    let whole = ShotRequest::read(&args(json!({
        "clip": { "x": 0, "y": 10, "width": 640, "height": 480 },
    })))
    .unwrap();
    let mut session = Session::new();
    let frames = whole.frames(&mut session, &context(), None).unwrap();
    let wire = frames[0].to_wire();
    assert!(wire.contains("\"height\":480"), "{wire}");
    let err =
        ShotRequest::read(&args(json!({ "clip": { "x": 0, "y": 0, "width": 640 } }))).unwrap_err();
    assert_eq!(err.code(), &AxCode::InvalidArgs);
    assert!(err.subject().contains("height"));
}

#[test]
fn every_capture_states_the_cap_and_the_reply_is_judged_against_it() {
    let request = ShotRequest::read(&args(json!({ "action": "screenshot" }))).unwrap();
    let mut session = Session::new();
    let frames = request.frames(&mut session, &context(), None).unwrap();
    let wire = frames[0].to_wire();
    assert!(wire.contains("\"imageSize\""), "{wire}");
    assert!(wire.contains("1920"), "{wire}");
    assert!(SHOT_MAX_EDGE_PX.admit(1920, 1080).is_ok());
    let err = SHOT_MAX_EDGE_PX.admit(1921, 1080).unwrap_err();
    assert_eq!(err.code(), &AxCode::InvalidArgs);
    assert!(err.recovery().contains("1920"), "{}", err.recovery());
}

#[test]
fn a_format_whose_size_this_build_cannot_read_is_refused_rather_than_guessed() {
    let err = Shot::read(&json!({ "data": ONE_RED_PIXEL }), ImageType::Jpeg).unwrap_err();
    assert_eq!(err.code(), &AxCode::WireMismatch);
    assert!(err.recovery().contains("png"));
    assert_eq!(
        Shot::read(&json!({}), ImageType::Png).unwrap_err().code(),
        &AxCode::WireMismatch
    );
    assert_eq!(
        Shot::read(&json!({ "data": "not base64 at all!" }), ImageType::Png)
            .unwrap_err()
            .code(),
        &AxCode::WireMismatch
    );
}
