// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const FIXTURE_REGISTER: &str =
    "[function_length]\nbudget_lines = 200\n\n[argument_count]\nbudget_arguments = 4\n";

#[test]
fn a_long_zig_function_is_named_and_a_long_zig_file_is_not() {
    let root = crate::root::fixture::relocated("length-zig");
    crate::root::fixture::write(&root, REGISTER, FIXTURE_REGISTER);
    let mut zig = String::from("const std = @import(\"std\");\npub fn long() void {\n");
    zig.push_str(&"    _ = 0;\n".repeat(199));
    zig.push_str("}\n");
    for index in 0..200 {
        zig.push_str(&format!("const filler{index}: u8 = 0;\n"));
    }
    zig.push_str(
        "test \"a long test\" {\n    const helper = struct {\n        fn inner() void {\n",
    );
    zig.push_str(&"            _ = 0;\n".repeat(210));
    zig.push_str("        }\n    };\n    helper.inner();\n}\n");
    crate::root::fixture::write(&root, "tools/k/zig/long.zig", &zig);
    let found = check(&root).map(|all| {
        all.into_iter()
            .map(|v| format!("{}: {}", v.location, v.violation))
            .collect::<Vec<_>>()
    });
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(
        found.map_err(|err| err.to_string()),
        Ok(vec!["tools/k/zig/long.zig:2: long is 201 lines".to_owned()])
    );
}

#[test]
fn a_source_file_passes_at_five_hundred_lines_and_fails_at_five_hundred_one() {
    let root = crate::root::fixture::relocated("length-file-budget");
    crate::root::fixture::write(&root, REGISTER, FIXTURE_REGISTER);
    crate::root::fixture::write(
        &root,
        "tools/k/src/a.rs",
        &"// filler\n".repeat(FILE_LINE_LIMIT),
    );
    let accepted = check(&root).unwrap();
    assert!(
        accepted
            .iter()
            .all(|finding| finding.location != "tools/k/src/a.rs"),
        "{accepted:#?}"
    );
    crate::root::fixture::write(
        &root,
        "tools/k/src/a.rs",
        &"// filler\n".repeat(FILE_LINE_LIMIT.saturating_add(1)),
    );
    let rejected = check(&root).unwrap();
    assert!(
        rejected
            .iter()
            .any(|finding| finding.location == "tools/k/src/a.rs"
                && finding.violation.contains("501 lines")),
        "{rejected:#?}"
    );
    let scope = crate::source::Scope::new(&["tools/k/src/a.rs".to_owned()]).unwrap();
    assert!(
        check_scoped(&root, &scope)
            .unwrap()
            .iter()
            .any(|finding| finding.location == "tools/k/src/a.rs")
    );
    let empty = crate::source::Scope::new(&[]).unwrap();
    assert!(check_scoped(&root, &empty).unwrap().is_empty());
    std::fs::remove_dir_all(&root).unwrap();
}
