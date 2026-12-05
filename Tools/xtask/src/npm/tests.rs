// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::lockfile::{document, manifest_of};
use super::{RUNTIME, judge_runtime};

#[test]
fn the_runtime_allowlist_is_judged_in_both_directions() {
    let judged = |names: &[&str]| {
        let listed: Vec<String> = names
            .iter()
            .map(|name| format!(r#""{name}": "1""#))
            .collect();
        let body = format!(r#"{{"dependencies": {{{}}}}}"#, listed.join(", "));
        let mut out = Vec::new();
        judge_runtime(
            &manifest_of(&document("package.json", &body).unwrap()),
            &mut out,
        );
        out
    };

    let extra: Vec<&str> = RUNTIME.iter().copied().chain(["lodash"]).collect();
    let out = judged(&extra);
    assert_eq!(out.len(), 1);
    assert!(out[0].violation.contains("lodash"));

    let missing: Vec<&str> = RUNTIME
        .iter()
        .copied()
        .filter(|name| *name != "solid-js")
        .collect();
    let out = judged(&missing);
    assert_eq!(out.len(), 1);
    assert!(out[0].violation.contains("solid-js"));

    assert!(judged(&RUNTIME).is_empty());
}
