// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![cfg(unix)]

use super::*;

fn addr(raw: &str) -> Address {
    Address::parse(raw).unwrap()
}

#[test]
fn a_dangling_link_for_a_buildings_city_md_is_not_a_missing_one() {
    let dir = tempfile::tempdir().unwrap();
    let lab = addr("lab");
    let own = crate::policy::governed(dir.path(), &lab).join(CITY_FILE);
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(dir.path().join("gone.md"), &own).unwrap();

    assert_eq!(city_prompt_path(dir.path(), &lab).unwrap(), own);
}
