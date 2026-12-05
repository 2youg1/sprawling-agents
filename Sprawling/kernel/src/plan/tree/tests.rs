// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::error::AxCode;
use crate::node_id::NodeId;
use crate::spine::{RoadmapShape, check_roadmap_shape};
fn tree(text: &str) -> PlanTree {
    let RoadmapShape::WellFormed { rows } = check_roadmap_shape(text) else {
        panic!("the fixture parses");
    };
    PlanTree::build(rows).expect("the fixture is a tree")
}
const HEAD: &str = "\
| # | Item | Weight | Needs | Status | Evidence |
|---|------|--------|-------|--------|----------|
";

#[test]
fn a_refusal_points_at_a_node_the_caller_may_take() {
    let plan = tree(&format!(
        "{HEAD}\
| 1 | taken | 1 |  | In progress | |
| 2 | free | 1 |  | Not started | |
"
    ));
    let refusal = plan.claim(&NodeId::parse("1").unwrap()).unwrap_err();
    assert_eq!(
        refusal.code(),
        &AxCode::GoalConflict,
        "two runs wanting one node is a goal conflict"
    );
    assert!(
        refusal.recovery().contains("claim 2"),
        "{}",
        refusal.recovery()
    );
}
