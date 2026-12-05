// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const REGISTERED: &str = concat!(
    r#"{ name = "kernel::gate", file = "Sprawling/kernel/src/gate.rs", "#,
    r#"owns = "five gates", shape = "decision", since = "S2", "#,
    r#"status = "planned", spec = "kernel-SPEC.md#8-27" }"#,
);

const BAD_STATUS: &str = concat!(
    r#"{ name = "kernel::a", file = "Sprawling/kernel/src/a.rs", "#,
    r#"owns = "x", shape = "decision", since = "S2", "#,
    r#"status = "done", spec = "s.md#8-1" }"#,
);

const EMPTY_DUTY: &str = concat!(
    r#"{ name = "kernel::b", file = "Sprawling/kernel/src/b.rs", "#,
    r#"owns = "   ", shape = "decision", since = "S2", "#,
    r#"status = "built", spec = "s.md#8-1" }"#,
);

fn map_of(entries: &[&str]) -> Map {
    let body = entries.join(",\n  ");
    toml::from_str(&format!("module = [\n  {body},\n]\n")).expect("a module map")
}

fn product() -> [Member; 1] {
    [Member {
        package: "kernel".to_owned(),
        lib: Some("kernel".to_owned()),
        dir: "Sprawling/kernel".to_owned(),
        role: members::Role::Product,
        depends_on: BTreeSet::new(),
        publish: members::Publish::Registry,
        roots: Vec::new(),
    }]
}

#[test]
fn a_bad_status_a_duplicate_and_an_empty_duty_are_each_refused() {
    let mut violations = Vec::new();
    let found = rows(
        &map_of(&[BAD_STATUS, EMPTY_DUTY, REGISTERED, REGISTERED]),
        &product(),
        &mut violations,
    );
    assert_eq!(found.len(), 1);
    assert_eq!(violations.len(), 3);
    assert!(violations.iter().all(|held| held.location.contains(MAP)));
    assert!(
        violations
            .iter()
            .any(|held| held.violation.contains("empty `owns`"))
    );
}

#[test]
fn an_unregistered_zig_file_is_named() {
    let root = crate::root::fixture::relocated("modmap-zig");
    crate::root::fixture::write(
        &root,
        MAP,
        "module = [\n  { name = \"k::a\", file = \"tools/k/src/a.rs\", owns = \"a module\", \
         shape = \"value\", since = \"T\", status = \"built\", spec = \"k-SPEC.md#8-9\" },\n  \
         { name = \"k::zig::step\", file = \"tools/k/zig/step.zig\", owns = \"a leaf's steps\", \
         shape = \"data\", since = \"T\", status = \"built\", spec = \"k-SPEC.md#8-9\" },\n]\n",
    );
    crate::root::fixture::write(&root, "tools/k/src/lib.rs", "mod a;\n");
    crate::root::fixture::write(&root, "tools/k/zig/step.zig", "");
    crate::root::fixture::write(&root, "tools/k/zig/leaf.zig", "");
    let found = check(&root).map(|all| {
        all.into_iter()
            .map(|v| format!("{}: {}", v.location, v.violation))
            .collect::<Vec<_>>()
    });
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        found.map_err(|err| err.to_string()),
        Ok(vec![
            "tools/k/zig/leaf.zig: file is not registered in the module map".to_owned()
        ])
    );
}
