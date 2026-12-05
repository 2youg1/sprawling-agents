// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::as_conversions,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::*;

pub(super) fn no_offload(cap: u64) -> PackContext<'static> {
    PackContext {
        cap_bytes: cap,
        stamp: None,
        net_notice: false,
        steer: None,
        reminder: None,
        offload: None,
        sieve: None,
        adviser: None,
    }
}

#[test]
fn oversized_but_small_results_truncate_without_storing() {
    let prose = "The first sentence says what this result is about. ".repeat(40);
    let out = package(prose.as_bytes(), no_offload(100)).unwrap();
    assert!(out.content.starts_with("The first sentence"));
    assert!(out.content.contains("[truncated: "));
    assert!(
        out.events.is_empty(),
        "invariant 3: lossy-without-restore stores nothing"
    );
}
