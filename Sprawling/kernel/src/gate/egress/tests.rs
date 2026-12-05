// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
#[test]
fn an_allowlist_matches_on_label_boundaries_not_on_text() {
    let list = EgressAllowlist::new(vec![".Example.com".to_owned(), "docs.rs".to_owned()]);
    assert!(list.admits("example.com"));
    assert!(list.admits("api.example.com"));
    assert!(list.admits("EXAMPLE.COM"), "hosts are case-insensitive");
    assert!(
        !list.admits("notexample.com"),
        "a suffix test would allow this"
    );
    assert!(!list.admits("example.com.evil.test"));
}

#[test]
fn local_and_private_targets_are_not_egress_at_all() {
    let list = EgressAllowlist::default();
    assert!(matches!(
        egress_target(&list, &EgressTarget::Loopback),
        EgressOutcome::Allow { .. }
    ));
    assert!(
        matches!(
            egress_target(&list, &EgressTarget::Private),
            EgressOutcome::Allow { .. }
        ),
        "a confidential building must still reach its own inference server"
    );
}
