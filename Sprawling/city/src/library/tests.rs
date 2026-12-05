// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::test_store::Store;
use super::*;

fn configured(root: &Path, shelves: &[&str]) {
    let governed = root.join(kernel::RESERVED_PREFIX);
    std::fs::create_dir_all(&governed).unwrap();
    let listed: Vec<String> = shelves.iter().map(|one| format!("\"{one}\"")).collect();
    std::fs::write(
        governed.join(kernel::layout::CONFIG_FILE),
        format!("[skills]\nshelves = [{}]\n", listed.join(", ")),
    )
    .unwrap();
}

#[test]
fn a_missing_external_shelf_is_empty_and_a_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    configured(dir.path(), &["~/not-here"]);
    assert!(Store::new().scan(dir.path(), None, &home).all().is_empty());

    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("not-here"), "a file, not a shelf\n").unwrap();
    let err = Store::new().try_scan(dir.path(), None, &home).unwrap_err();
    assert_eq!(*err.code(), AxCode::ConfigInvalid);
    assert!(err.subject().contains("not-here"), "{}", err.subject());
}

#[test]
fn a_relative_shelf_path_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    configured(dir.path(), &["../elsewhere"]);
    let err = Store::new()
        .try_scan(dir.path(), None, dir.path())
        .unwrap_err();
    assert_eq!(*err.code(), AxCode::ConfigInvalid);
    assert!(
        err.recovery().contains("absolute"),
        "a refusal that will not say the rule cannot be acted on: {}",
        err.recovery()
    );
}
