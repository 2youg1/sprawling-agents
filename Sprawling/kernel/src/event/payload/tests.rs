// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::locator::B3Hash;

fn draft(kind: EventKind) -> EventDraft {
    EventDraft {
        run: RunId::CITY,
        t: TimeMs::new(0),
        who: "city".to_string(),
        addr: None,
        kind,
        data: Payload::empty(),
        ig: false,
    }
}

#[test]
fn canonical_line_is_stable_and_omits_empty_optionals() {
    let record = EventRecord::from_draft(
        draft(EventKind::CityInitialized),
        Seq::FIRST,
        B3Hash::from_bytes([0; 32]),
    );
    let line = record.canonical_line().unwrap();
    let text = String::from_utf8(line.clone()).unwrap();
    assert!(text.starts_with("{\"v\":2,\"run\":\""), "{text}");
    assert!(
        !text.contains("\"addr\""),
        "None addr must be omitted: {text}"
    );
    assert!(!text.contains("\"ig\""), "false ig must be omitted: {text}");
    assert!(!text.ends_with('\n'), "line terminator is the adapter's");
    insta::assert_snapshot!("genesis_line", text);
}

#[test]
fn canonical_line_keeps_declaration_order_with_addr_and_ig() {
    let mut d = draft(EventKind::BuildingCreated);
    d.addr = Some(crate::address::Address::parse("lab").unwrap());
    d.ig = true;
    let record =
        EventRecord::from_draft(d, Seq::FIRST.next().unwrap(), B3Hash::from_bytes([17; 32]));
    let text = String::from_utf8(record.canonical_line().unwrap()).unwrap();
    let order = [
        "\"v\"", "\"run\"", "\"seq\"", "\"prev\"", "\"t\"", "\"who\"", "\"addr\"", "\"kind\"",
        "\"data\"", "\"ig\"",
    ];
    let mut last = 0;
    for key in order {
        let at = text
            .find(key)
            .unwrap_or_else(|| panic!("{key} missing in {text}"));
        assert!(at >= last, "{key} out of order in {text}");
        last = at;
    }
    insta::assert_snapshot!("building_created_line", text);
}
