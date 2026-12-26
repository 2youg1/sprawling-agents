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

#[test]
fn a_refusal_names_the_waiting_room_even_when_the_contract_uses_a_short_id() {
    let source = NodeId::parse("lab/source").unwrap();
    let source_contract = NodeContract::new(
        source.clone(),
        "collect records".to_owned(),
        BTreeSet::new(),
        Vec::new(),
        Address::parse(source.as_str()).unwrap(),
        "lab/room1".to_owned(),
        "records exist".to_owned(),
        "stop when ready".to_owned(),
    )
    .unwrap();
    let graph = Underway::new(
        Workshop::new(vec![source_contract, node("report", &["lab/source"])]).unwrap(),
        [source.clone()].into(),
        crate::DelegateDesk::new(
            kernel::Depth::Root,
            Address::parse("lab").unwrap(),
            crate::StartCheck::new(|_room: &Address| Ok(())),
        ),
    );
    let hash = kernel::B3Hash::digest(b"refused");
    let claim = crate::Claim::new(source, Locator::cas(hash), hash, "lab/source".to_owned());
    let refusal = AxError::failure(AxCode::ModelUnchosen, "select a model", "missing model")
        .with_recovery("choose a model");
    let back = crate::Handback::unstarted(claim, &refusal).in_workshop(Some(&graph), None);
    let crate::Handback::Stopped { because, .. } = back else {
        panic!("a refusal must not produce an artifact")
    };
    assert!(because.contains("E_MODEL_UNCHOSEN"));
    assert!(because.contains("choose a model"));
    assert!(
        because.contains("lab/report waits for lab/source (owner: lab/room1)"),
        "{because}"
    );
}
