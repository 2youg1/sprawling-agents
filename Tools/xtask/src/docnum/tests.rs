// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn values() -> Readings {
    [
        ("wire_v".to_owned(), "31".to_owned()),
        ("gate_count".to_owned(), "20".to_owned()),
    ]
    .into_iter()
    .collect()
}

#[test]
fn a_stale_span_is_refused_with_the_command_that_repairs_it() {
    let text = "the wire is at <!-- xtask:begin wire_v -->15<!-- xtask:end -->.\n";
    let found = spans(text).expect("the markers are well formed");
    let mut out = Vec::new();
    judge("ARCHITECTURE.md", &found[0], &values(), &mut out);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].location, "ARCHITECTURE.md:1");
    assert!(out[0].violation.contains("wire::WIRE_V says `31`"));
    assert_eq!(
        out[0].alternative,
        "run `cargo xtask docnum --write` and commit the result"
    );
}
