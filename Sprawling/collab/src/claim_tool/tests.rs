// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::{Arc, Mutex};

use kernel::{Tool, ToolCall, ToolName};

use super::*;

pub(super) const PLAN: &str = "\
# Roadmap

| # | Item | Weight | Needs | Status | Evidence |
|---|------|--------|-------|--------|----------|
| 1 | wire the kiln | 1 |  | Not started |  |
| 2 | glaze tests | 1 |  | In progress |  |
| 3 | fire the batch | 1 | 2 | Not started |  |
";

pub(super) fn desk() -> Arc<Mutex<ClaimDesk>> {
    Arc::new(Mutex::new(ClaimDesk::new(
        "potter@lab.1".to_owned(),
        Address::parse("lab/room1").unwrap(),
        PLAN.to_owned(),
        Booking::new(|_| Ok(())),
    )))
}

pub(super) fn call(args: Value) -> ToolCall {
    ToolCall {
        id: "tu_1".to_owned(),
        name: ToolName::parse("plan").unwrap(),
        args: Payload::new(args.as_object().unwrap().clone()).unwrap(),
    }
}

pub(super) fn node(raw: &str) -> NodeId {
    NodeId::parse(raw).unwrap()
}

#[test]
fn a_node_somebody_else_is_working_on_is_refused_with_a_ready_one() {
    let shared = desk();
    let tool = ClaimTool::new(Arc::clone(&shared)).unwrap();
    let refusal = tool
        .invoke(&call(serde_json::json!({ "action": "claim", "node": "2" })))
        .unwrap_err();
    assert_eq!(refusal.code(), &AxCode::GoalConflict);
    assert!(refusal.subject().contains("In progress"));
    assert!(
        refusal.recovery().contains("claim 1"),
        "the third part names a node the caller may actually take: {}",
        refusal.recovery()
    );
    assert!(
        shared.lock().unwrap().roadmap().is_none(),
        "a refusal writes nothing"
    );
}

#[test]
fn a_plan_that_does_not_parse_refuses_with_the_repair() {
    let shared = Arc::new(Mutex::new(ClaimDesk::new(
        "potter@lab.1".to_owned(),
        Address::parse("lab/room1").unwrap(),
        "no table here".to_owned(),
        Booking::new(|_| Ok(())),
    )));
    let tool = ClaimTool::new(Arc::clone(&shared)).unwrap();
    let refusal = tool
        .invoke(&call(serde_json::json!({ "action": "list" })))
        .unwrap_err();
    assert!(refusal.recovery().contains("six-column"));
}

#[test]
fn the_tool_refuses_a_call_bearing_another_tools_name() {
    let tool = ClaimTool::new(desk()).unwrap();
    let refusal = tool
        .invoke(&ToolCall {
            id: "tu_x".to_owned(),
            name: ToolName::parse("signal").unwrap(),
            args: Payload::empty(),
        })
        .unwrap_err();
    assert_eq!(refusal.code(), &AxCode::InvalidArgs);
    assert_eq!(
        tool.meta().name.as_str(),
        "plan",
        "a refusal must not poison the tool"
    );
}
