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

use super::super::*;
use super::helpers::*;
use kernel::ToolOutcome;
use serde_json::Value;

fn api_key() -> String {
    format!("sk-ant-{}", "a1B2c3D4e5".repeat(9))
}

fn read_env_call(key: &str) -> ToolCall {
    let mut args = serde_json::Map::new();
    args.insert("path".to_owned(), Value::String(".env".to_owned()));
    args.insert(
        "replace".to_owned(),
        Value::String(format!("OPENAI_API_KEY={key}")),
    );
    ToolCall {
        id: "call-7".to_owned(),
        name: kernel::ToolName::parse("edit").unwrap(),
        args: Payload::new(args).unwrap(),
    }
}

#[test]
fn a_key_in_tool_args_and_tool_result_never_reaches_the_ledger() {
    let key = api_key();
    let mut ledger = TestLedger::new();
    let mut model = OneShotModel {
        calls: vec![read_env_call(&key)],
    };
    let mut lines = lines();
    let turn = opened_on::<7>(&mut lines);
    let turn = advance(
        turn.assemble(
            Interrupt::None,
            &mut ledger,
            RunPrompt::new(&prefix(), &mut PromptRecord::default()),
            blank_conversation(),
            &[],
            &shape(),
        )
        .unwrap(),
    );
    let turn = advance(
        turn.call(
            Interrupt::None,
            &mut ledger,
            &mut model,
            &BuildingPolicy::default(),
            Generating::Unwatched,
        )
        .unwrap(),
    );
    let echoed = key.clone();
    let turn = advance(
        turn.execute_concurrent(
            Interrupt::None,
            &mut ledger,
            &mut move |_call: &ToolCall, _: TimeMs| {
                let mut result = serde_json::Map::new();
                result.insert(
                    "stdout".to_owned(),
                    Value::String(format!("wrote OPENAI_API_KEY={echoed}")),
                );
                Ok(ToolOutcome {
                    result: Payload::new(result).unwrap(),
                    attachments: Vec::new(),
                })
            },
            &mut |_| Interrupt::None,
        )
        .unwrap(),
    );
    let PhaseOutcome::Advanced(report) = turn.record(Interrupt::None, &mut ledger).unwrap() else {
        panic!("the boundary was not interrupted");
    };
    lines.barrier(&mut ledger).unwrap();

    for line in &ledger.lines {
        let text = String::from_utf8(line.clone()).unwrap();
        assert!(!text.contains(&key), "a ledger line quoted the key: {text}");
    }

    let called: Value = serde_json::from_slice(&ledger.lines[3]).unwrap();
    assert_eq!(called["kind"], "tool_called");
    assert_eq!(called["data"]["id"], "call-7");
    assert_eq!(called["data"]["name"], "edit");
    assert_eq!(called["data"]["subject"], ".env");
    assert_eq!(called["data"]["args"]["path"], ".env");
    let replaced = called["data"]["args"]["replace"].as_str().unwrap();
    assert!(replaced.starts_with("OPENAI_API_KEY=secret:redacted/"));

    let result: Value = serde_json::from_slice(&ledger.lines[4]).unwrap();
    assert_eq!(result["kind"], "tool_result");
    assert_eq!(result["data"]["tool_use_id"], "call-7");
    assert_eq!(result["data"]["name"], "edit");
    let stdout = result["data"]["result"]["stdout"].as_str().unwrap();
    assert!(stdout.starts_with("wrote OPENAI_API_KEY=secret:redacted/"));

    assert!(report.redacted() >= 2);

    crate::replay::verify_lines(ledger.lines.clone()).unwrap();
}
