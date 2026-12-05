// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#[test]
fn crate_size_rejects_one_byte_over_the_registry_limit() {
    let directory = tempfile::tempdir().unwrap();
    let archive = directory.path().join("sprawling.crate");
    let file = std::fs::File::create(&archive).unwrap();
    file.set_len(10_485_760).unwrap();
    assert!(super::check_archive_size(&archive).unwrap().is_none());
    file.set_len(10_485_761).unwrap();
    let violation = super::check_archive_size(&archive).unwrap().unwrap();
    assert_eq!(violation.gate, "crate-size");
    assert!(violation.violation.contains("10485761"));
}
