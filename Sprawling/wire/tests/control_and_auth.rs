// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use wire::PairingToken;
use wire::verify;

#[test]
fn a_minted_token_verifies_against_its_own_digest_and_nothing_else() {
    let (token, shown) = PairingToken::mint([0x11u8; 32]);
    let digest = token.digest();

    assert!(verify(Some(&shown), &digest), "the code shown must work");
    assert!(!verify(Some("not-the-code"), &digest));
    assert!(
        !verify(None, &digest),
        "a missing token is not an empty token"
    );
}
