// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::worker::*;

#[test]
fn opening_a_city_gives_an_older_building_the_rules_it_lacks() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("proj")).unwrap();
    crate::worker::genesis::form(
        dir.path(),
        Adopt::Named(&[Address::parse("proj").unwrap()]),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    let ignore = dir.path().join("proj").join(".gitignore");
    std::fs::write(&ignore, "Roadmap.md\nMemo.md\n").unwrap();

    RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();

    let rules = std::fs::read_to_string(&ignore).unwrap();
    assert!(
        rules.starts_with("Roadmap.md\nMemo.md\n") && rules.lines().any(|line| line == "JOB.md"),
        "{rules}"
    );
}
