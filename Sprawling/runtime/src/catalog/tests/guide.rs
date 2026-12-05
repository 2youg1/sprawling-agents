// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn resolve_run_hands_back_the_target_or_one_refusal() {
    let mut catalog = Catalog::new();
    catalog.file(&sized("apps_mail")).unwrap();

    let resolved = catalog
        .resolve_run(&call(serde_json::json!({
            "op": "run", "name": "apps_mail", "args": { "query": "invoices", "limit": 3 }
        })))
        .unwrap();
    assert_eq!(
        resolved,
        ToolCall {
            id: "toolu_1".to_owned(),
            name: ToolName::parse("apps_mail").unwrap(),
            args: Payload::of(&serde_json::json!({ "query": "invoices", "limit": 3 })).unwrap(),
        }
    );

    let itself = catalog
        .resolve_run(&call(
            serde_json::json!({ "op": "run", "name": "tool", "args": {} }),
        ))
        .unwrap_err();
    assert_eq!(*itself.code(), AxCode::InvalidArgs);
    let unknown = catalog
        .resolve_run(&call(
            serde_json::json!({ "op": "run", "name": "apps_mai", "args": {} }),
        ))
        .unwrap_err();
    assert_eq!(*unknown.code(), AxCode::InvalidArgs);
    assert!(unknown.nearby().iter().any(|name| name == "apps_mail"));
    for misfit in [
        serde_json::json!({ "op": "run", "name": "apps_mail", "args": { "limit": 3 } }),
        serde_json::json!({ "op": "run", "name": "apps_mail", "args": { "query": 7 } }),
        serde_json::json!({ "op": "run", "name": "apps_mail", "args": { "query": "x", "folder": "in" } }),
        serde_json::json!({ "op": "run", "name": "apps_mail", "args": "invoices" }),
    ] {
        let refused = catalog.resolve_run(&call(misfit)).unwrap_err();
        assert_eq!(*refused.code(), AxCode::InvalidArgs);
        assert!(
            refused.recovery().contains("\"required\":[\"query\"]"),
            "the refusal carries the schema: {}",
            refused.recovery()
        );
    }
}
