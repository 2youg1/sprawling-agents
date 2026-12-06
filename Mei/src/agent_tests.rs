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

use std::cell::Cell;
use std::collections::VecDeque;

use crate::error::Error;

use super::*;

fn request() -> Value {
    json!({"model": "m", "messages": [{"role": "user", "content": "go"}]})
}

fn response(stop: &str, content: Value) -> Value {
    json!({"stop_reason": stop, "content": content})
}

struct Script {
    answers: VecDeque<Value>,
    executed: Vec<String>,
    steers: VecDeque<Vec<String>>,
    fail_exec: bool,
    drained: Cell<usize>,
    steered_during_exec: Cell<bool>,
}

impl Script {
    fn answers(answers: Vec<Value>) -> Script {
        Script {
            answers: VecDeque::from(answers),
            executed: Vec::new(),
            steers: VecDeque::new(),
            fail_exec: false,
            drained: Cell::new(0),
            steered_during_exec: Cell::new(false),
        }
    }
}

impl Ports for Script {
    fn post(
        &mut self,
        _request: &mut dyn Transcript,
        _pulse: &mut dyn Write,
    ) -> Result<crate::transport::MessagesReply> {
        let json = self.answers.pop_front().unwrap().to_string();
        Ok(serde_json::from_str(&json).unwrap())
    }

    fn exec(&mut self, code: &str) -> Result<Execution> {
        self.steered_during_exec.set(self.drained.get() > 0);
        if self.fail_exec {
            return Err(Error::from(protocol(
                "execute Python",
                "the interpreter died",
                "start a new Mei process",
            )));
        }
        self.executed.push(code.to_owned());
        Ok(Execution {
            content: Value::String(format!("out:{code}")),
            failed: false,
            previews: Vec::new(),
        })
    }

    fn steer(&mut self) -> Result<Vec<String>> {
        self.drained.set(self.drained.get().saturating_add(1));
        Ok(self.steers.pop_front().unwrap_or_default())
    }
}

fn drive(answers: Vec<Value>) -> (Result<String>, Value, String, Vec<String>) {
    let mut request = request();
    let mut trace = Vec::new();
    let mut ports = Script::answers(answers);
    let result = run(&mut request, &mut ports, &mut trace);
    (
        result,
        request,
        String::from_utf8(trace).unwrap(),
        ports.executed,
    )
}

#[test]
fn usage_is_traced_as_mei_obs_and_not_appended_to_messages() {
    let mut request = request();
    let mut trace = Vec::new();
    let mut ports = Script::answers(vec![json!({
        "stop_reason": "end_turn",
        "content": "answer",
        "usage": {"input_tokens": 3, "output_tokens": 1}
    })]);
    let answer = run(&mut request, &mut ports, &mut trace).unwrap();
    assert_eq!(answer, "answer");
    assert_eq!(request["messages"].as_array().unwrap().len(), 2);
    let trace: Vec<Value> = String::from_utf8(trace)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        trace,
        vec![
            json!({"type": "mei.obs", "kind": "usage", "usage": {"input_tokens": 3, "output_tokens": 1}}),
            json!({"role": "user", "content": "go"}),
            json!({"role": "assistant", "content": "answer", "stop_reason": "end_turn"})
        ]
    );
}

#[test]
fn a_wave_runs_in_order_and_preserves_thinking() {
    let thinking = json!({"type": "thinking", "thinking": "why", "signature": "signed"});
    let first = response(
        "tool_use",
        json!([
            thinking.clone(),
            {"type": "tool_use", "name": "python", "id": "a", "input": {"code": "x = 40"}},
            {"type": "tool_use", "name": "python", "id": "b", "input": {"code": "x += 2; print(x)"}}
        ]),
    );
    let (answer, request, trace, executed) = drive(vec![first, response("end_turn", json!("42"))]);
    assert_eq!(answer.unwrap(), "42");
    assert_eq!(executed, ["x = 40", "x += 2; print(x)"]);
    assert_eq!(request["messages"][1]["content"][0], thinking);
    let results = request["messages"][2]["content"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0]["tool_use_id"], "a");
    assert_eq!(results[0]["content"], "out:x = 40");
    assert_eq!(results[1]["tool_use_id"], "b");
    assert_eq!(results[1]["content"], "out:x += 2; print(x)");
    assert_eq!(
        trace
            .lines()
            .filter(|line| line.contains("\"kind\":\"tool_start\""))
            .count(),
        2
    );
}

#[test]
fn a_tool_call_with_a_wrong_code_type_gets_a_paired_error() {
    let (answer, request, _, executed) = drive(vec![
        response(
            "tool_use",
            json!([{"type": "tool_use", "name": "python", "id": "bad-code", "input": {"code": 42}}]),
        ),
        response("end_turn", json!("recovered")),
    ]);
    assert_eq!(answer.unwrap(), "recovered");
    assert!(executed.is_empty());
    assert_eq!(
        request["messages"][2],
        json!({"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": "bad-code", "is_error": true, "content": TOOL_WAVE_ERROR}
        ]})
    );
}

#[test]
fn unpairable_waves_continue_without_replaying_the_invalid_envelope() {
    for content in [
        json!([{"type": "tool_use", "name": "python", "input": {"code": "raise RuntimeError()"}}]),
        json!([
            {"type": "tool_use", "name": "python", "id": "same", "input": {"code": "x = 1"}},
            {"type": "tool_use", "name": "python", "id": "same", "input": {"code": "x = 2"}}
        ]),
        json!([
            {"type": "tool_use", "name": "python", "id": "valid-id", "input": {"code": "x = 1"}},
            {"type": "tool_use", "name": "shell", "id": "bad id", "input": {"code": "x = 2"}}
        ]),
        json!([{"type": "tool_use", "name": "web.search", "id": "valid-id", "input": {"code": "q"}}]),
        json!([{"type": "tool_use", "name": "python", "id": "bad-input", "input": "x = 1"}]),
        json!([]),
    ] {
        let (answer, request, trace, executed) = drive(vec![
            response("tool_use", content.clone()),
            response("end_turn", json!("recovered")),
        ]);
        assert_eq!(answer.unwrap(), "recovered");
        assert!(executed.is_empty());
        assert_eq!(
            request["messages"],
            json!([
                {"role": "user", "content": "go"},
                {"role": "user", "content": TOOL_WAVE_ERROR},
                {"role": "assistant", "content": "recovered"}
            ])
        );
        assert!(trace.lines().any(|line| {
            serde_json::from_str::<Value>(line).unwrap()
                == json!({"type": "mei.obs", "kind": "tool_wave_unpairable", "content": content})
        }));
    }
}
