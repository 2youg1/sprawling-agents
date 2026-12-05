// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn web_search_switches_to_the_next_account_at_once_when_a_key_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let worker = worker_holding(dir.path(), &["alpha", "beta"]);
    let (url, seen) = hosted("vendor_search", vendor_schema(), |sent| {
        match sent.key.as_deref() {
            Some("key-alpha") => Reply::Status(401),
            _ => Reply::Answer,
        }
    });
    let tool = offered(&worker, dir.path(), &vendor(&url, &["alpha", "beta"]));

    search(&tool, serde_json::json!({"query": "anything"})).unwrap();

    assert_eq!(
        calls_from(&seen, "key-alpha").len(),
        1,
        "alpha is asked once"
    );
    assert_eq!(
        calls_from(&seen, "key-beta")
            .iter()
            .filter(|s| s.method() == "tools/call")
            .count(),
        1,
        "and beta answers the call"
    );
}
