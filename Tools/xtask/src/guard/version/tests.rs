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
[workspace.package]
version = "0.0.8"

[workspace.dependencies]
serde = "1"
kernel = { package = "sprawling-kernel", path = "Sprawling/kernel", version = "=0.0.8" }
wire = { package = "sprawling-wire", path = "Sprawling/wire", version = "=0.0.8", default-features = false }
"#;

const MEMBER: &str = r#"
[package]
name = "sprawling-k"

[dependencies]
kernel = { workspace = true }
serde = { workspace = true }
"#;

fn judged(workspace: &str, member: &str) -> Vec<Violation> {
    pins(&read(workspace), &[("crates/k".to_owned(), read(member))])
}

#[test]
fn a_path_dependency_without_a_version_is_named() {
    let unpinned = WORKSPACE.replace(
        "path = \"Sprawling/kernel\", version = \"=0.0.8\"",
        "path = \"Sprawling/kernel\"",
    );
    let found = judged(&unpinned, MEMBER);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(
        found[0].location,
        "Cargo.toml [workspace.dependencies] kernel"
    );
    assert!(found[0].violation.contains("absent"), "{found:#?}");
}
