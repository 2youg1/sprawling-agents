// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_package_outside_the_checkout_is_refused() {
    let metadata = serde_json::json!({
        "workspace_root": "/checkout",
        "packages": [{
            "name": "elsewhere",
            "manifest_path": "/other/elsewhere/Cargo.toml",
            "targets": [],
            "dependencies": [],
            "metadata": null,
        }],
    });
    let verdict = read(&metadata);
    assert!(
        matches!(&verdict, Err(XtaskError::OutsideCheckout { package, .. }) if package == "elsewhere"),
        "{verdict:?}"
    );
}
