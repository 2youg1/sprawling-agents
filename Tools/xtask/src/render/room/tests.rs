// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

use browser::survey::{Cut, Overflow, Sampled, TextRun};

const AT: &str = "gallery 390 dark";

fn el(tag_role: (&str, &str), name: &str, at: [i64; 4], parent: i64) -> Drawn {
    let [left, top, width, height] = at;
    Drawn {
        tag: tag_role.0.to_owned(),
        role: tag_role.1.to_owned(),
        name: name.to_owned(),
        left,
        top,
        width,
        height,
        depth: 0,
        parent,
        across: Overflow::Shows,
        down: Overflow::Shows,
        sampled: Sampled::Words,
        first_mark: -1,
        underlined: false,
        fill: None,
        class: String::new(),
        text: None,
    }
}

fn words(name: &str, at: [i64; 4]) -> Drawn {
    Drawn {
        text: Some(TextRun {
            ink: None,
            px_x100: 1400,
            cut: Cut::Fits,
        }),
        ..el(("P", "-"), name, at, -1)
    }
}

fn crushed(drawn: &[Drawn]) -> Vec<Violation> {
    let mut out = Vec::new();
    no_text_is_crushed(drawn, AT, &mut out);
    out
}

#[test]
fn a_sentence_set_one_glyph_to_a_line_is_caught() {
    let found = crushed(&[words("城的原话", [300, 40, 18, 88])]);
    assert_eq!(found.len(), 1, "one crushed sentence, one finding");
    assert!(found[0].location.starts_with(AT));
}
