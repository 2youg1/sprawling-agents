// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]

use super::*;

fn read(text: &str) -> toml::Value {
    toml::from_str(text).unwrap()
}

const WORKSPACE: &str = r#"
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
as_conversions = "deny"
"#;

const LEAF_MANIFEST: &str = r#"
[package]
name = "sprawling-desktop-ffi"

[lints.rust]
unsafe_code = "deny"

[lints.clippy]
unwrap_used = "deny"
as_conversions = "deny"
"#;

const MEMBER: &str = r#"
[package]
name = "sprawling-k"

[lints]
workspace = true
"#;

fn judged(leaf: &str, member: &str) -> Vec<Violation> {
    tables(
        &read(WORKSPACE),
        &[
            ("crates/k".to_owned(), read(member)),
            (LEAVES[0].to_owned(), read(leaf)),
            (LEAVES[1].to_owned(), read(LEAF_MANIFEST)),
        ],
    )
}

#[test]
fn a_lint_the_leaf_no_longer_carries_is_refused_and_named() {
    let weakened = LEAF_MANIFEST.replace("as_conversions = \"deny\"", "");
    let found = judged(&weakened, MEMBER);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found[0].location,
        "Sprawling/desktop/ffi/Cargo.toml [lints.clippy] as_conversions"
    );
    assert!(found[0].violation.contains("absent"), "{found:#?}");
    assert!(found[0].alternative.contains("RECORDED"), "{found:#?}");
}
