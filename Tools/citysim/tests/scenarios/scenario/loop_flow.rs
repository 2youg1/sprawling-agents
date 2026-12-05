// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn the_loop_is_byte_deterministic() {
    let one = run_scenario(scenario(None)).unwrap();
    let two = run_scenario(scenario(None)).unwrap();
    assert_eq!(one.lines, two.lines, "same scenario, same bytes");
}
