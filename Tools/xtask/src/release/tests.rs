// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_path_from_one_machine_is_caught_and_a_url_is_not() {
    assert!(machine_path("see https://example.invalid/a/b").is_none());
    assert!(machine_path("run it in /tmp/city or /etc/hosts").is_none());
    assert!(machine_path("~/cities/first is fine").is_none());
    assert!(machine_path("nothing here").is_none());
    assert!(machine_path(r"C:\repo\crates").is_none());
    assert!(machine_path("C:/windows/system32").is_none());

    assert!(machine_path(r"C:\Users\someone\WORKSPACE\city").is_some());
    assert!(machine_path("d:/users/someone/work").is_some());
    assert!(machine_path("/home/someone/cities/first").is_some());
    assert!(machine_path("/Users/someone/cities").is_some());
    assert!(machine_path("stored under /root/city").is_some());
    let found = machine_path(r"the log said C:\Users\someone\a\b\c\d\e").unwrap();
    assert!(found.chars().count() <= 20);
    assert!(!found.contains("the log said"));
    let chinese = machine_path(r"日志里写的是 C:\Users\someone\city").unwrap();
    assert!(chinese.starts_with(":\\users\\"), "{chinese}");
}
