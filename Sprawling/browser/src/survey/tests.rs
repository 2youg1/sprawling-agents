// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn el(tag: &str, at: [i64; 4], parent: i64) -> Drawn {
    let [left, top, width, height] = at;
    Drawn {
        tag: tag.to_owned(),
        role: "-".to_owned(),
        name: String::new(),
        left,
        top,
        width,
        height,
        depth: if parent < 0 { 2 } else { 4 },
        parent,
        across: Overflow::Shows,
        down: Overflow::Shows,
        sampled: Sampled::Frame,
        first_mark: -1,
        underlined: false,
        fill: None,
        class: String::new(),
        text: None,
    }
}

fn page(drawn: Vec<Drawn>, declared: Declared) -> Page {
    Page {
        drawn,
        declared,
        painted_by: PaintSource::ThePage,
    }
}

fn nothing_declared() -> Declared {
    Declared::of(Vec::new(), Vec::new(), Vec::new())
}

fn holder() -> Drawn {
    el("DIV", [0, 0, 400, 400], -1)
}

#[test]
fn a_box_outside_what_holds_it_is_refused() {
    let drawn = vec![holder(), el("BUTTON", [500, 12, 200, 40], 0)];
    let measured = page(drawn, nothing_declared());
    let found = judge(&measured);
    assert!(
        found
            .iter()
            .any(|one| matches!(one.finding, Finding::Escapes { .. })
                && matches!(one.standing(), Standing::Refused)),
        "an escape must stop a build",
    );
}
