// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![expect(
    clippy::expect_used,
    reason = "identify the failed durable queue scenario step"
)]

use super::{Mailbox, Request, respond};

#[test]
fn keeps_sequences_across_restart_and_expiry() {
    let dir = tempfile::tempdir().expect("relay directory");
    let span = || Mailbox {
        capability: blake3::hash(b"fixture only"),
        path: dir.path().join("relay-test.mailbox"),
        max_bytes: 6,
        ttl_seconds: 2,
    };
    let put = |key, ciphertext| Request::Put { key, ciphertext };
    assert_eq!(
        respond(&span(), put([1; 16], b"opaque"), 20).expect("store"),
        [0]
    );
    assert_eq!(
        respond(&span(), put([1; 16], b"opaque"), 21).expect("retry"),
        [0]
    );
    assert_eq!(
        respond(&span(), put([1; 16], b"other"), 21).expect("conflict"),
        [1]
    );
    assert_eq!(
        respond(&span(), put([2; 16], b"more"), 21).expect("quota"),
        [2]
    );
    let get = |cursor| Request::Get { cursor };
    let retained = respond(&span(), get(0), 21).expect("read after reopening");
    assert_eq!(retained.get(1..9), Some(1u64.to_be_bytes().as_slice()));
    assert_eq!(retained.get(25..), Some(b"opaque".as_slice()));
    assert_eq!(respond(&span(), get(0), 22).expect("expired history"), [3]);
    assert_eq!(
        respond(&span(), put([3; 16], b"new"), 22).expect("after expiry"),
        [0]
    );
    let next = respond(&span(), get(1), 22).expect("next sequence");
    assert_eq!(next.get(1..9), Some(2u64.to_be_bytes().as_slice()));
    assert_eq!(next.get(25..), Some(b"new".as_slice()));
}
