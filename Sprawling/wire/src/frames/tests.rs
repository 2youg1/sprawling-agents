// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(feature = "schema")]

use super::*;

#[test]
fn the_schema_document_holds_both_roots_and_every_command() {
    let document = wire_schema();
    let defs = document.get("$defs").and_then(|d| d.as_object()).unwrap();
    assert!(defs.contains_key("ClientFrame"), "client root");
    assert!(defs.contains_key("ServerFrame"), "server root");
    let command = serde_json::to_string(defs.get("Command").unwrap()).unwrap();
    for name in COMMAND_NAMES {
        let mut snake = String::new();
        for (index, ch) in name.chars().enumerate() {
            if ch.is_ascii_uppercase() && index > 0 {
                snake.push('_');
            }
            snake.push(ch.to_ascii_lowercase());
        }
        assert!(
            command.contains(&format!("\"{snake}\"")),
            "{name} on the wire"
        );
    }
    assert!(
        defs.get("NoSecret") == Some(&serde_json::Value::Bool(false)),
        "a credential over the wire satisfies nothing"
    );
    assert_eq!(wire_schema(), document, "the document is a pure function");
}
