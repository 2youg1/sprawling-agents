// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn request(branch: &str, implementer: &str) -> OpenRequest {
    OpenRequest {
        node: NodeId::parse(branch).unwrap(),
        project: kernel::Address::parse("lab").unwrap(),
        implementer: implementer.to_owned(),
        branch: branch.to_owned(),
        commit: "0123456789abcdef0123456789abcdef01234567".to_owned(),
    }
}

fn tool(who: &str, branch: Option<&str>, open: Vec<OpenRequest>) -> (PrTool, Arc<Mutex<PrDesk>>) {
    let desk = Arc::new(Mutex::new(PrDesk::new(
        who.to_owned(),
        Address::parse("lab/room1").unwrap(),
        branch.map(str::to_owned),
        branch.and_then(|b| NodeId::parse(b).ok()),
        open,
    )));
    let tool = PrTool::new(Address::parse("lab/room1").unwrap(), Arc::clone(&desk)).unwrap();
    (tool, desk)
}

fn call(args: Value) -> ToolCall {
    ToolCall {
        id: "tu_1".to_owned(),
        name: ToolName::parse("pr").unwrap(),
        args: Payload::new(args.as_object().unwrap().clone()).unwrap(),
    }
}

#[test]
fn a_positive_check_waits_for_admission() {
    let (checker, desk) = tool("lab/tests", None, vec![request("tree-a", "lab/room1")]);
    let outcome = checker
        .invoke(&call(serde_json::json!({
            "action": "check",
            "branch": "tree-a",
            "passed": true,
        })))
        .unwrap();
    let receipt = outcome.result.as_map();
    assert_eq!(receipt["merged"], false);
    assert_eq!(receipt["status"], "pending_admission");
    assert_eq!(
        receipt["reviewed_commit"],
        request("tree-a", "lab/room1").commit
    );
    assert_eq!(receipt["verified_by"], "lab/tests");
    let effects = desk.lock().unwrap().take_effects();
    assert!(matches!(effects[0], PrEffect::Merged { .. }));
}

#[test]
fn a_negative_check_rejects_the_reviewed_commit() {
    let (second, desk) = tool("lab/tests", None, vec![request("tree-b", "lab/room1")]);
    let outcome = second
        .invoke(&call(serde_json::json!({
            "action": "check",
            "branch": "tree-b",
            "passed": false,
            "why": "the tests do not run",
        })))
        .unwrap();
    let listed = second
        .invoke(&call(serde_json::json!({"action":"list"})))
        .unwrap();
    assert_eq!(listed.result.as_map()["requests"], serde_json::json!([]));
    let again = second.invoke(&call(serde_json::json!({
        "action": "check", "branch": "tree-b", "passed": true
    })));
    assert_eq!(again.unwrap_err().code(), &AxCode::InvalidArgs);
    let receipt = outcome.result.as_map();
    assert_eq!(receipt["merged"], false);
    assert_eq!(receipt["status"], "rejected");
    assert_eq!(
        receipt["reviewed_commit"],
        request("tree-b", "lab/room1").commit
    );
    assert_eq!(receipt["why"], "the tests do not run");
    let effects = desk.lock().unwrap().take_effects();
    match &effects[0] {
        PrEffect::Rejected { why, .. } => assert_eq!(why, "the tests do not run"),
        other => panic!("a failed check rejects, not {other:?}"),
    }
}

#[test]
fn a_run_without_a_tree_has_nothing_to_offer_and_says_so() {
    let (tool, _desk) = tool("lab/room1", None, Vec::new());
    let refusal = tool
        .invoke(&call(serde_json::json!({ "action": "open" })))
        .unwrap_err();
    assert_eq!(refusal.code(), &AxCode::ToolUnavailable);
    assert!(refusal.recovery().contains("review"));
}

#[test]
fn the_request_list_carries_the_commit_a_reviewer_can_check() {
    let open = request("tree-a", "lab/room1");
    let expected = open.commit.clone();
    let (checker, _) = tool("lab/tests", None, vec![open]);
    let result = checker
        .invoke(&call(serde_json::json!({ "action": "list" })))
        .unwrap()
        .result;
    assert_eq!(result.as_map()["requests"][0]["commit"], expected);
}

#[test]
fn a_run_cannot_offer_its_checkout_twice_before_settlement() {
    let (writer, desk) = tool("lab/room1", Some("tree-a"), Vec::new());
    writer
        .invoke(&call(serde_json::json!({"action":"open"})))
        .unwrap();
    assert!(
        writer
            .invoke(&call(serde_json::json!({"action":"open"})))
            .is_err()
    );
    assert_eq!(desk.lock().unwrap().take_effects().len(), 1);
}

#[test]
fn another_project_may_offer_a_branch_with_the_same_name() {
    let mut outside = request("tree-a", "garden/room1");
    outside.project = Address::parse("garden").unwrap();
    let (writer, desk) = tool("lab/room1", Some("tree-a"), vec![outside]);
    writer
        .invoke(&call(serde_json::json!({"action":"open"})))
        .unwrap();
    assert_eq!(desk.lock().unwrap().take_effects().len(), 1);
}

#[test]
fn a_duplicate_branch_name_requires_the_project_before_a_vote_is_taken() {
    let local = request("tree-a", "lab/room1");
    let mut outside = request("tree-a", "garden/room1");
    outside.project = Address::parse("garden").unwrap();
    outside.commit = "b".repeat(40);
    let (checker, desk) = tool("lab/room2", None, vec![local.clone(), outside.clone()]);
    for mut args in [
        serde_json::json!({}),
        serde_json::json!({"project":"elsewhere"}),
        serde_json::json!({"project":"garden"}),
        serde_json::json!({"project":false}),
    ] {
        args["action"] = "check".into();
        args["branch"] = "tree-a".into();
        args["passed"] = true.into();
        assert!(checker.invoke(&call(args)).is_err());
    }
    assert!(desk.lock().unwrap().take_effects().is_empty());
    let result = checker
        .invoke(&call(serde_json::json!({
            "action":"check","branch":"tree-a","project":"lab","passed":true
        })))
        .unwrap();
    assert_eq!(result.result.as_map()["project"], "lab");
    assert_eq!(result.result.as_map()["reviewed_commit"], local.commit);
    assert!(
        checker
            .invoke(&call(serde_json::json!({
               "action":"check","branch":"tree-a","passed":true
            })))
            .is_err()
    );
    let listed = checker
        .invoke(&call(serde_json::json!({"action":"list"})))
        .unwrap();
    let rows = listed.result.as_map()["requests"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["project"], "garden");
    assert_eq!(rows[0]["commit"], outside.commit);
}

#[test]
fn a_closed_project_keeps_its_local_checker_and_hides_outside_names() {
    let local = request("tree-a", "lab/room1");
    let mut outside = request("tree-a", "garden/room1");
    outside.project = Address::parse("garden").unwrap();
    let (checker, desk) = tool("lab/room2", None, vec![local, outside]);
    let home = Address::parse("lab").unwrap();
    desk.lock().unwrap().bind_reader(Arc::new(move |target| {
        kernel::address::may_read(&home, target, || Ok(true))
    }));
    let list = checker
        .invoke(&call(serde_json::json!({"action":"list"})))
        .unwrap();
    let rows = list.result.as_map()["requests"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["project"], "lab");
    let result = checker
        .invoke(&call(serde_json::json!({
            "action":"check", "branch":"tree-a", "passed":true
        })))
        .unwrap();
    assert_eq!(result.result.as_map()["project"], "lab");
}
