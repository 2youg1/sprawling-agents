// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn the_register_holds_the_count_and_a_gallery_without_a_page_is_refused() {
    let register: toml::Value =
        toml::from_str("[talk_controls]\nbest_count = 6\nslack_count = 0\n").unwrap();
    let held = |counted: Option<u64>| {
        let mut out = Vec::new();
        talk_controls_within_register(counted, &register, "gallery 1280", &mut out);
        out.into_iter()
            .map(|found| found.violation)
            .collect::<Vec<_>>()
    };
    assert_eq!(held(Some(6)), Vec::<String>::new());
    assert_eq!(held(Some(5)), Vec::<String>::new());
    assert_eq!(
        held(Some(7)),
        [
            "the most crowded conversation page stands 7 controls; the register accepted 6 and 0 more"
        ]
    );
    assert_eq!(held(None), ["the gallery draws no conversation page"]);
}
