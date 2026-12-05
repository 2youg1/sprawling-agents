// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::path::Path;

use kernel::AxCode;

use super::super::{Place, land};

fn listed(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn chosen(target: &Path) -> Result<(), AxCode> {
    land(Place::Chosen(target), b"{}").map_err(|err| *err.code())
}

#[test]
fn an_export_never_lands_in_protected_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = dir.path().join(".sprawling");
    let git = dir.path().join(".GIT");
    std::fs::create_dir_all(&ledger).unwrap();
    std::fs::create_dir_all(&git).unwrap();
    assert_eq!(
        (
            chosen(&ledger.join("day.json")),
            chosen(&git.join("day.json")),
            listed(&ledger),
            listed(&git)
        ),
        (
            Err(AxCode::OutsideWriteDomain),
            Err(AxCode::OutsideWriteDomain),
            Vec::<String>::new(),
            Vec::<String>::new()
        )
    );
}
