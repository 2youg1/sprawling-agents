// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::*;

fn compacted(text: &str, budget: ByteLen) -> Cut {
    let size = ByteLen::new(u64::try_from(text.len()).unwrap_or(u64::MAX));
    match plan(detect(text), size, budget) {
        Shrink::Keep | Shrink::MustOffload => Cut::whole(text),
        Shrink::Cut(strategy) => shorten(text, strategy, budget),
    }
}

#[test]
fn a_long_document_is_cut_at_sections_and_keeps_its_headings() {
    let mut doc = String::from("# One\n\nintro\n\n");
    for n in 0..200 {
        doc.push_str(&format!(
            "## Section {n}\n\n{}\n\n",
            "body words here. ".repeat(6)
        ));
    }
    let cut = compacted(&doc, ByteLen::new(600));
    assert_eq!(cut.place, Elided::Middle, "{}", cut.text);
    assert!(cut.text.len() <= doc.len(), "never longer than the input");
    assert!(
        cut.text.matches("## Section ").count() >= 5,
        "the headings of sections whose bodies were dropped survive: {}",
        cut.text
    );
    let marker = elision::gap_marker(cut.dropped);
    let carried = cut.text.len().saturating_sub(marker.len());
    let dropped = usize::try_from(cut.dropped.get()).unwrap();
    assert_eq!(
        carried.saturating_add(dropped),
        doc.len(),
        "the reported loss plus the surviving bytes is the input"
    );
}
