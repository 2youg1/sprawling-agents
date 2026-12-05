// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(clippy::unwrap_used, reason = "test code")]

use super::*;

#[test]
fn the_gate_rejects_a_real_fixture_and_accepts_a_clean_one() {
    let root = crate::root::fixture::relocated("comments-gate");
    crate::root::fixture::write(&root, "tools/k/src/a.rs", "// only a comment\n");
    let found = check(&root).unwrap();
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found.first().map(|finding| finding.location.as_str()),
        Some("tools/k/src/a.rs")
    );
    crate::root::fixture::write(&root, "tools/k/src/a.rs", "pub fn clear() {}\n");
    assert!(check(&root).unwrap().is_empty());
    std::fs::remove_dir_all(&root).unwrap();
}
