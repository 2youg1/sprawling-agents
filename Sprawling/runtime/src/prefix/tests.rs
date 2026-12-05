// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn doc(addr: &str, body: &str) -> SourceDoc {
    SourceDoc {
        addr: Address::parse(addr).unwrap(),
        bytes: Some(body.as_bytes().to_vec()),
    }
}

fn plan() -> PrefixPlan {
    PrefixPlan {
        city: vec![doc("city.md", "be a good city")],
        building: vec![
            doc("b/building.md", "house rules"),
            doc("city.md", "duplicate of the city file"),
            SourceDoc {
                addr: Address::parse("b/missing.md").unwrap(),
                bytes: None,
            },
        ],
        resident: vec![doc("b/urbanite.md", "who i am")],
        run: vec![doc("b/room/job.md", "locator line")],
        caps: SegmentCaps::startup_default(),
    }
}

#[test]
fn built_prefix_is_deterministic_and_notes_account_everything() {
    let one = build_prefix(plan()).unwrap();
    let two = build_prefix(plan()).unwrap();
    assert_eq!(one.segment_hashes(), two.segment_hashes());
    let payload = serde_json::to_value(
        one.prompt_payload(&BreakpointPlan::for_conversation(&[]))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        payload,
        serde_json::to_value(
            two.prompt_payload(&BreakpointPlan::for_conversation(&[]))
                .unwrap()
        )
        .unwrap(),
        "A4: same plan, same payload bytes"
    );
    let building = &payload["segments"][1];
    let skipped = building["skipped"].as_array().unwrap();
    assert!(
        skipped
            .iter()
            .any(|s| s["addr"] == "city.md" && s["reason"] == "duplicate")
    );
    assert!(
        skipped
            .iter()
            .any(|s| s["addr"] == "b/missing.md" && s["reason"] == "unreadable")
    );
    assert_eq!(
        payload["breakpoints"],
        serde_json::json!(["city", "building", "resident"])
    );
}
