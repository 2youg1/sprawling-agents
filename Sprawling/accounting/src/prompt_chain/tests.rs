// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::collections::BTreeSet;

use kernel::Address;

use super::{RuleScope, nested_rules};

fn at(spelled: &str) -> Address {
    Address::parse(spelled).unwrap()
}

fn write(root: &std::path::Path, relative: &str, bytes: &[u8]) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "lab/.sprawling/RULES.toml",
        b"confidential = false\nwrite = \"everything\"\n",
    );
    write(dir.path(), "lab/pkg/AGENTS.md", b"package rules\n");
    write(dir.path(), "lab/pkg/probe/AGENTS.md", b"probe rules\n");
    write(
        dir.path(),
        "lab/run/AGENTS.md",
        b"the run room is already frozen\n",
    );
    write(dir.path(), "lab/pkg/probe/a.rs", b"pub fn a() {}\n");
    write(dir.path(), "lab/pkg/probe/b.rs", b"pub fn b() {}\n");
    write(dir.path(), "lab/a.rs", b"pub fn shallow() {}\n");
    dir
}

fn scope(root: &std::path::Path) -> RuleScope {
    RuleScope {
        city_root: root.to_path_buf(),
        building: at("lab"),
        room: at("lab"),
        bound: super::read_bound(root, at("lab")),
    }
}

#[test]
fn worktree_rules_use_the_main_city_authorization() {
    let main = project();
    let tree = project();
    write(
        main.path(),
        "secret/.sprawling/RULES.toml",
        b"confidential = true\nwrite = \"everything\"\n",
    );
    write(tree.path(), "secret/rules.txt", b"private text\n");
    let rule = tree.path().join("lab/pkg/AGENTS.md");
    std::fs::remove_file(&rule).unwrap();
    std::os::unix::fs::symlink("../../secret/rules.txt", rule).unwrap();
    let mut scope = scope(tree.path());
    scope.bound = super::read_bound(main.path(), at("lab"));
    let candidates = nested_rules(
        scope,
        &runtime::RuleContext {
            admitted: at("lab/pkg/probe/a.rs"),
            landed: at("lab/pkg/probe/a.rs"),
        },
        &BTreeSet::new(),
        &mut || false,
    );
    assert!(
        candidates
            .iter()
            .all(|candidate| !candidate.text.contains("private text"))
    );
    assert_eq!(candidates.len(), 1);
}
