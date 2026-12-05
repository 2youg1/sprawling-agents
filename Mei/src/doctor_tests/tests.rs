// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::disallowed_methods,
    reason = "test code"
)]

use super::*;

#[test]
fn path_probes_skip_nonexecutables_and_record_the_absolute_candidate() {
    use std::os::unix::fs::PermissionsExt as _;
    let directory = tempfile::tempdir().unwrap();
    let bad = directory.path().join("bad");
    let good = directory.path().join("good");
    std::fs::create_dir(&bad).unwrap();
    std::fs::write(bad.join("uv"), []).unwrap();
    std::fs::set_permissions(bad.join("uv"), std::fs::Permissions::from_mode(0o644)).unwrap();
    compile_uv_fixture(&good);
    let path = std::env::join_paths([bad, good]).unwrap();
    let uv = probe_uv_search(Some(path)).unwrap().unwrap();
    assert_eq!(uv.version, "0.12.3");
    assert!(uv.executable.is_absolute());
}
