// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::shim_rows;

#[test]
fn a_mismatched_mei_shim_package_is_reported() {
    let root = std::env::temp_dir().join(format!("sprawling-mei-shim-{}", std::process::id()));
    if root.exists() {
        std::fs::remove_dir_all(&root).unwrap();
    }
    let dir = root.join("Tools/xtask/src/channel");
    std::fs::create_dir_all(&dir).unwrap();
    let shim = dir.join("shim.js");
    let valid = include_str!("../channel/shim.js");
    std::fs::write(&shim, valid).unwrap();
    assert!(shim_rows(&root).unwrap().is_empty());

    std::fs::write(
        &shim,
        valid.replace("@sprawling/mei-darwin-arm64", "@sprawling/mei-darwin-x64"),
    )
    .unwrap();
    let found = shim_rows(&root).unwrap();
    assert!(
        found
            .iter()
            .any(|row| row.violation.contains("no Mei entry maps `darwin arm64`")),
        "{found:#?}"
    );
    std::fs::remove_dir_all(root).unwrap();
}
