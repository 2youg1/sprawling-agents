// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::unwrap_used, reason = "test fixtures")]

use super::super::ReviewChecks;
use kernel::{Payload, ToolCall, ToolName};

fn checking(id: &str, commit: &str) -> ToolCall {
    ToolCall {
        id: id.to_owned(),
        name: ToolName::parse("exec").unwrap(),
        args: Payload::of(&serde_json::json!({ "command": "run-tests", "check": commit })).unwrap(),
    }
}

#[test]
fn a_declared_check_needs_its_own_exit_and_a_fresh_review() {
    let left = "1".repeat(40);
    let right = "2".repeat(40);
    let a = checking("a", &left);
    let b = checking("b", &left);
    let c = checking("c", &right);
    let pass = |commit: &str| {
        Payload::of(&serde_json::json!({ "check": commit, "exit_code": 0 })).unwrap()
    };
    for incomplete in [
        serde_json::json!({ "check": left, "exit_code": 2 }),
        serde_json::json!({ "check": left, "handle": 3, "background": [{ "exit_code": 0 }] }),
        serde_json::json!({ "check": left, "outcome": "signalled" }),
        serde_json::json!({ "check": right, "exit_code": 0 }),
        serde_json::json!({ "exit_code": 0 }),
    ] {
        let mut checks = ReviewChecks::default();
        assert_eq!(checks.passed(&left), None);
        checks.started(&a);
        checks.started(&b);
        checks.started(&c);
        assert_eq!(checks.passed(&left), Some(false));
        checks.returned(&b, &Payload::of(&incomplete).unwrap());
        checks.returned(&c, &pass(&right));
        checks.returned(&a, &pass(&left));
        assert_eq!(checks.passed(&left), Some(false));
        assert_eq!(checks.passed(&right), Some(true));
        assert_eq!(checks.passed("main"), None);
        assert_eq!(ReviewChecks::default().passed(&right), None);
    }
}
