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

use serde_json::json;

use super::*;
use crate::playback::tests::{addr, city};

fn tool(root: &Path) -> PlaybackTool {
    PlaybackTool::new(root, addr("lab"), addr("lab/a")).unwrap()
}

fn call(args: Value) -> ToolCall {
    ToolCall {
        id: "call-1".to_owned(),
        name: ToolName::parse(ACTION).unwrap(),
        args: Payload::new(args.as_object().cloned().unwrap()).unwrap(),
    }
}

fn answered(root: &Path, args: Value) -> Result<Value, AxCode> {
    tool(root)
        .invoke(&call(args))
        .map(|outcome| Value::Object(outcome.result.as_map().clone()))
        .map_err(|err| *err.code())
}

fn exports(root: &Path) -> PathBuf {
    CityLayout::new(root).playback_exports().join("lab")
}

#[test]
fn a_confidential_building_never_reaches_a_residents_export_and_the_export_checks() {
    let (dir, _) = city();
    let exported = answered(dir.path(), json!({"action": "export", "name": "day"})).unwrap();
    let bytes = std::fs::read(exports(dir.path()).join("day.json")).unwrap();
    let bundle: Value = serde_json::from_slice(&bytes).unwrap();
    let checked = answered(dir.path(), json!({"action": "check", "file": "day.json"})).unwrap();
    assert_eq!(
        (
            exported["file"].clone(),
            bundle["source"]["reader"].clone(),
            String::from_utf8(bytes).unwrap().contains("secret-plan"),
            bundle["withheld"]["buildings"].clone(),
            checked["structure"].clone(),
            checked["source"].clone(),
        ),
        (
            json!("day.json"),
            json!({"resident": "lab"}),
            false,
            json!([{"building": "vault", "reason": "confidential"}]),
            json!({"status": "passed"}),
            json!({"status": "passed"}),
        )
    );
}
