// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::event::record::{Rendering, ToolAnswer};
use kernel::{Payload, ToolName};

use super::shown;

#[test]
fn a_door_refusal_carries_its_rule_its_violation_and_the_way_open() {
    let kernel::gate::GateOutcome::Deny { refusal } = kernel::gate::command(&kernel::TaintSet::of(
        kernel::TaintSource::new("arrival:github").unwrap(),
    )) else {
        panic!("a tainted run's command was allowed");
    };
    let drawn = shown(
        Rendering::V2,
        &ToolName::parse("exec").unwrap(),
        &ToolAnswer::Failed {
            error: Payload::of(&*refusal).unwrap(),
        },
    )
    .unwrap();
    assert_eq!(
        drawn,
        format!(
            "E_TAINTED_ACTION run a command: exec; {recovery}; rule: {rule}; {violation}; instead: {alternative}",
            recovery = refusal.recovery(),
            rule = refusal.gate().unwrap().rule(),
            violation = refusal.gate().unwrap().violation(),
            alternative = refusal.gate().unwrap().alternative(),
        )
    );
}
