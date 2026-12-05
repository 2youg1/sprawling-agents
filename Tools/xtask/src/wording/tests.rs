// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn found(src: &str) -> Vec<String> {
    markup::handed_to_a_reader(src)
        .into_iter()
        .map(|said| format!("{}: {}", said.seat, said.left))
        .collect()
}

#[test]
fn class_lists_routes_and_wire_values_are_not_words_a_reader_was_given() {
    let src = r##"
      <a class="flex items-center gap-base text-label" href="#/city" role="link">
        {say("nav_city")}
      </a>
      <span data-kind="model_called">{run.addr}</span>
    "##;
    assert!(found(src).is_empty(), "{:?}", found(src));
}
