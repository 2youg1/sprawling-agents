// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use kernel::Depth;

fn tool() -> (
    WorkshopTool,
    std::sync::Arc<std::sync::Mutex<WorkshopDesk>>,
    std::sync::Arc<std::sync::Mutex<DelegateDesk>>,
) {
    let desk = std::sync::Arc::new(std::sync::Mutex::new(WorkshopDesk::new(
        "lab/room1".to_owned(),
        FanIn::new(),
        std::collections::BTreeSet::new(),
    )));
    let delegates = std::sync::Arc::new(std::sync::Mutex::new(DelegateDesk::new(
        Depth::Root,
        Address::parse("lab").unwrap(),
        crate::delegate_tool::StartCheck::new(|_room: &Address| Ok(())),
    )));
    let tool = WorkshopTool::new(
        std::sync::Arc::clone(&desk),
        std::sync::Arc::clone(&delegates),
    )
    .unwrap();
    (tool, desk, delegates)
}

fn lay_out(nodes: Value) -> ToolCall {
    let mut args = Map::new();
    args.insert("op".to_owned(), Value::String("lay_out".to_owned()));
    args.insert("nodes".to_owned(), nodes);
    ToolCall {
        id: "c1".to_owned(),
        name: ToolName::parse("workshop").unwrap(),
        args: Payload::new(args).unwrap(),
    }
}

fn node(room: &str, depends_on: &[&str]) -> Value {
    serde_json::json!({
        "room": room,
        "goal": format!("build {room}"),
        "done_check": "the tests pass",
        "stop": "when the tests pass, or after three attempts",
        "depends_on": depends_on,
    })
}

#[test]
fn a_cycle_is_refused_and_nothing_is_handed_down() {
    let (tool, _desk, delegates) = tool();
    let err = tool
        .invoke(&lay_out(serde_json::json!([
            node("lab/a", &["lab/b"]),
            node("lab/b", &["lab/a"]),
        ])))
        .unwrap_err();
    assert!(err.recovery().contains("cycle"));
    assert!(delegates.lock().unwrap().take().is_empty());
}

#[test]
fn an_unknown_verb_is_refused_rather_than_rounded_to_the_harmless_one() {
    let (tool, _desk, _delegates) = tool();
    let mut args = Map::new();
    args.insert("op".to_owned(), Value::String("close".to_owned()));
    let err = tool
        .invoke(&ToolCall {
            id: "c4".to_owned(),
            name: ToolName::parse("workshop").unwrap(),
            args: Payload::new(args).unwrap(),
        })
        .unwrap_err();
    assert_eq!(err.code(), &AxCode::InvalidArgs);
}

#[test]
fn workshop_dependencies_and_handoffs_keep_the_exact_room_address() {
    let (tool, desk, delegates) = tool();
    let first = "lab/helper east";
    let literal = "lab/helper%20east";
    let other = "lab/helper_east";
    let last = "lab/校对　东";
    let sent = tool
        .invoke(&lay_out(serde_json::json!([
            node(first, &[]),
            node(literal, &[]),
            node(other, &[]),
            node(last, &[first]),
        ])))
        .unwrap();
    let items = sent.result.as_map();
    assert_eq!(items.get("waiting"), Some(&serde_json::json!([last])));
    let mut handed = delegates.lock().unwrap().take();
    handed.sort_by(|a, b| a.room.cmp(&b.room));
    assert_eq!(
        handed
            .iter()
            .map(|work| work.room.as_str())
            .collect::<Vec<_>>(),
        [first, literal, other]
    );
    let mut graph = desk.lock().unwrap().take_underway().unwrap();
    let mut done = BTreeSet::from([
        NodeId::parse(literal).unwrap(),
        NodeId::parse(other).unwrap(),
    ]);
    assert!(graph.hand_next(&done).unwrap().is_empty());
    let back = contract_of(&node(first, &[]), "lab/lead").unwrap();
    done.insert(back.id().clone());
    let ready = graph.hand_next(&done).unwrap();
    assert_eq!(ready.len(), 1);
    assert_eq!(ready[0].room.as_str(), last);
    assert!(graph.hand_next(&done).unwrap().is_empty());
}

#[test]
fn a_bad_dependency_refuses_the_whole_graph_before_any_child_starts() {
    let first = "lab/helper east";
    for invalid in [
        serde_json::json!(first),
        serde_json::json!({"room": first}),
        serde_json::json!(true),
        serde_json::json!(3),
        serde_json::json!([first, null]),
        serde_json::json!([first, 3]),
        serde_json::json!([first, "lab/other/../here"]),
        serde_json::json!([first, "lab/old "]),
        serde_json::json!([first, "lab/unknown"]),
    ] {
        let (tool, desk, delegates) = tool();
        let mut last = node("lab/report", &[]);
        last["depends_on"] = invalid.clone();
        let refused = tool.invoke(&lay_out(serde_json::json!([node(first, &[]), last])));
        let handed = delegates.lock().unwrap().take();
        assert!(
            handed.is_empty(),
            "{invalid} handed down {} nodes",
            handed.len()
        );
        assert_eq!(refused.unwrap_err().code(), &AxCode::InvalidArgs);
        assert!(desk.lock().unwrap().take_underway().is_none());
        let valid = node("lab/report", &[first]);
        tool.invoke(&lay_out(serde_json::json!([node(first, &[]), valid])))
            .unwrap();
        assert_eq!(delegates.lock().unwrap().take().len(), 1);
    }
}

#[test]
fn absent_null_and_empty_dependency_lists_all_start_immediately() {
    let (tool, _desk, delegates) = tool();
    let mut absent = node("lab/without", &[]);
    absent.as_object_mut().unwrap().remove("depends_on");
    let mut nullable = node("lab/no list", &[]);
    nullable["depends_on"] = Value::Null;
    tool.invoke(&lay_out(serde_json::json!([
        absent,
        nullable,
        node("lab/empty", &[])
    ])))
    .unwrap();
    assert_eq!(delegates.lock().unwrap().take().len(), 3);
}

#[test]
fn an_empty_layout_does_not_take_the_runs_one_workshop() {
    let (tool, desk, delegates) = tool();
    let refused = tool.invoke(&lay_out(serde_json::json!([]))).unwrap_err();
    assert_eq!(refused.code(), &AxCode::InvalidArgs);
    assert!(desk.lock().unwrap().take_underway().is_none());
    assert!(delegates.lock().unwrap().take().is_empty());
    tool.invoke(&lay_out(serde_json::json!([node("lab/real", &[])])))
        .unwrap();
    assert_eq!(delegates.lock().unwrap().take().len(), 1);
}

#[test]
fn a_refusal_while_queueing_a_graph_does_not_leave_any_of_its_nodes_requested() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let (tool, desk, delegates) = tool();
    let seen = AtomicUsize::new(0);
    let changed = crate::delegate_tool::StartCheck::new(move |room| {
        if room.as_str() == "lab/second room" && seen.fetch_add(1, Ordering::Relaxed) == 1 {
            return Err(AxError::failure(
                AxCode::ConfigInvalid,
                "read the new workshop configuration",
                room.as_str(),
            )
            .with_recovery("restore the room configuration and try again"));
        }
        Ok(())
    });
    let mut queued = DelegateDesk::new(Depth::Root, Address::parse("lab").unwrap(), changed);
    let prior = |room| crate::delegate_tool::Delegated {
        room: Address::parse(room).unwrap(),
        task: "request accepted before the graph".to_owned(),
        goal: "checked".to_owned(),
        kind: kernel::DelegateKind::Ephemeral,
        difficulty: None,
    };
    queued.ask(prior("lab/already handed")).unwrap();
    assert_eq!(queued.hand_over().len(), 1);
    queued.ask(prior("lab/earlier")).unwrap();
    *delegates.lock().unwrap() = queued;
    let call = lay_out(serde_json::json!([
        node("lab/first room", &[]),
        node("lab/second room", &[]),
    ]));
    let refused = tool.invoke(&call).unwrap_err();
    assert_eq!(refused.code(), &AxCode::ConfigInvalid);
    assert!(desk.lock().unwrap().take_underway().is_none());
    let outstanding = delegates.lock().unwrap().hand_over();
    assert_eq!(
        outstanding
            .iter()
            .map(|work| work.room.as_str())
            .collect::<Vec<_>>(),
        ["lab/earlier"]
    );
    tool.invoke(&call).unwrap();
    assert_eq!(delegates.lock().unwrap().hand_over().len(), 2);
}
