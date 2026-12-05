// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(feature = "conformance")]

use super::*;

#[test]
fn the_tool_suite_passes_a_fail_closed_tool_and_bites_a_silent_router() {
    struct Echo {
        meta: ToolMeta,
        routes_any_name: bool,
    }
    impl Tool for Echo {
        fn meta(&self) -> &ToolMeta {
            &self.meta
        }
        fn invoke(&self, call: &ToolCall) -> Result<ToolOutcome, AxError> {
            if call.name != self.meta.name && !self.routes_any_name {
                return Err(
                    AxError::failure(AxCode::InvalidArgs, "call echo", call.name.as_str())
                        .with_recovery("call echo by its own name"),
                );
            }
            Ok(ToolOutcome {
                result: call.args.clone(),
                attachments: Vec::new(),
            })
        }
    }
    let echo = |routes_any_name| Echo {
        meta: ToolMeta {
            name: ToolName::parse("echo").unwrap(),
            disclosure: "answers with its arguments; call it to see a call arrive".into(),
            params: Payload::empty(),
            effect: Effect::Read,
            cost_tier: CostTier::Free,
            timeout: None,
            render: RenderIntent::Generic,
            temporal: Temporal::Timestamped,
        },
        routes_any_name,
    };
    conformance::assert_tool_conformance(&mut echo(false));
    let silent = std::panic::catch_unwind(|| {
        conformance::assert_tool_conformance(&mut echo(true));
    });
    assert!(
        silent.is_err(),
        "the suite must bite a tool that routes any name"
    );
}
