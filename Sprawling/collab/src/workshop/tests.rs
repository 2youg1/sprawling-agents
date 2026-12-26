// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn node(id: &str, deps: &[&str]) -> NodeContract {
    NodeContract::new(
        NodeId::parse(id).unwrap(),
        format!("produce {id}"),
        deps.iter()
            .map(|d| NodeId::parse(d).unwrap())
            .collect::<BTreeSet<NodeId>>(),
        Vec::new(),
        Address::parse(&format!("lab/{id}")).unwrap(),
        "lab/room1".to_owned(),
        "the test suite passes".to_owned(),
        "stop when the check passes".to_owned(),
    )
    .unwrap()
}

#[test]
fn a_dependency_on_a_node_nobody_wrote_is_refused() {
    let err = Workshop::new(vec![node("a", &["ghost"])]).unwrap_err();
    assert!(err.subject().contains("ghost"));
    assert!(err.recovery().contains("drop the dependency"));
}

#[test]
fn a_refused_ask_in_the_middle_of_hand_next_counts_nothing_as_handed() {
    let outside = NodeContract::new(
        NodeId::parse("b").unwrap(),
        "produce b".to_owned(),
        BTreeSet::new(),
        Vec::new(),
        Address::parse("yard/b").unwrap(),
        "lab/room1".to_owned(),
        "the test suite passes".to_owned(),
        "stop when the check passes".to_owned(),
    )
    .unwrap();
    let mut underway = Underway::new(
        Workshop::new(vec![node("a", &[]), outside]).unwrap(),
        BTreeSet::new(),
        crate::delegate_tool::DelegateDesk::new(
            kernel::Depth::Root,
            Address::parse("lab").unwrap(),
            crate::delegate_tool::StartCheck::new(|_room: &Address| Ok(())),
        ),
    );
    let err = underway.hand_next(&BTreeSet::new()).unwrap_err();
    assert_eq!(err.code(), &AxCode::CrossBuildingDenied);
    assert_eq!(underway.handed(), &BTreeSet::new());
}

#[test]
fn waiting_names_only_direct_unfinished_dependents_that_have_not_been_handed_down() {
    let id = |raw: &str| NodeId::parse(raw).unwrap();
    let graph = Underway::new(
        Workshop::new(vec![
            node("source", &[]),
            node("other", &[]),
            node("first", &["source"]),
            node("second", &["source", "other"]),
            node("downstream", &["first"]),
            node("started", &["source"]),
            node("done", &["source"]),
        ])
        .unwrap(),
        [id("source"), id("started")].into(),
        crate::DelegateDesk::new(
            kernel::Depth::Root,
            Address::parse("lab").unwrap(),
            crate::StartCheck::new(|_room: &Address| Ok(())),
        ),
    );
    let source = id("source");
    let done = id("done");
    let held = graph.handed().clone();
    let waiting = graph.waiting_for(&source, &[&done].into());
    assert_eq!(
        waiting
            .iter()
            .map(|node| node.id().as_str())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
    assert!(graph.waiting_for(&id("other"), &BTreeSet::new()).is_empty());
    assert!(graph.waiting_for(&source, &[&source].into()).is_empty());
    assert_eq!(graph.handed(), &held);
}
