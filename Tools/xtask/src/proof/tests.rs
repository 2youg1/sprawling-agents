// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::roster::in_file;

#[test]
fn a_harness_inside_an_inline_module_carries_that_module_in_its_name() {
    let text = "\
pub fn admit() {}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof]
    fn admit_is_total() {
        let capacity: u64 = kani::any();
    }
}
";
    let found = in_file(
        text,
        "kernel",
        "Sprawling/kernel/src/backpressure.rs",
        "backpressure",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "backpressure::verification::admit_is_total");
    assert_eq!(found[0].package, "kernel");
    assert_eq!(found[0].location, "Sprawling/kernel/src/backpressure.rs:7");
}

#[test]
fn two_harnesses_in_one_module_are_both_found() {
    let text = "\
#[cfg(kani)]
mod verification {
    #[kani::proof]
    fn first() {}

    #[kani::proof]
    fn second() {}
}
";
    let found = in_file(
        text,
        "kernel",
        "Sprawling/kernel/src/discard/verdict.rs",
        "discard::verdict",
    );
    let names: Vec<&str> = found.iter().map(|h| h.name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "discard::verdict::verification::first",
            "discard::verdict::verification::second"
        ]
    );
}

#[test]
fn a_plain_function_after_a_harness_is_not_one() {
    let text = "\
mod verification {
    #[kani::proof]
    fn proved() {}

    fn helper() {}
}
";
    let found = in_file(text, "kernel", "Sprawling/kernel/src/taint.rs", "taint");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "taint::verification::proved");
}

#[test]
fn a_module_declaration_without_a_body_opens_no_scope() {
    let text = "\
mod span;

#[cfg(kani)]
mod verification {
    #[kani::proof]
    fn total() {}
}
";
    let found = in_file(text, "kernel", "Sprawling/kernel/src/secret.rs", "secret");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "secret::verification::total");
}

#[test]
fn a_brace_inside_a_string_or_a_comment_does_not_close_a_module() {
    let text = "\
mod verification {
    // }
    const SHAPE: &str = \"}\";

    #[kani::proof]
    fn still_inside() {}
}
";
    let found = in_file(
        text,
        "kernel",
        "Sprawling/kernel/src/write_domain.rs",
        "write_domain",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].name, "write_domain::verification::still_inside");
}
