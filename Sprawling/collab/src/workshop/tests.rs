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
