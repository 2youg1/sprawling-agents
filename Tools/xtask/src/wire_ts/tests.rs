// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use serde_json::{Value, json};

use super::Constants;
use super::emit::emit;

fn document(defs: Value) -> Value {
    json!({ "$defs": defs })
}

fn constants() -> Constants {
    Constants {
        wire_v: 13,
        hash: "ab12".to_owned(),
        city_run: "00000000-0000-0000-0000-000000000000".to_owned(),
        body_px_min: 12,
        line_height_min: 1200,
        tracking_min: -50,
        default_effort: "high",
        slash: Vec::new(),
    }
}

#[test]
fn a_keyword_outside_the_subset_is_refused_by_name_and_place() {
    let refused = emit(
        &document(json!({
            "Odd": { "type": "object", "properties": { "x": { "allOf": [ { "type": "string" } ] } } },
        })),
        &constants(),
    )
    .expect_err("allOf is outside the subset");
    assert_eq!(refused.at, "Odd/properties/x");
    assert!(refused.why.contains("allOf"), "{}", refused.why);
}
