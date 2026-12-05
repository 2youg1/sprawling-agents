// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_light_pass_that_drew_a_dark_page_is_caught() {
    let passes = wanted().unwrap();
    let light = passes
        .iter()
        .find(|pass| pass.theme() == "light")
        .copied()
        .unwrap();
    assert!(light.disagrees(&Reported::read("0", "dark")).is_some());
    assert!(light.disagrees(&Reported::read("0", "light")).is_none());
}
