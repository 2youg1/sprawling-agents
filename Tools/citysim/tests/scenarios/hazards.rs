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

use gateway::Custodian;
use kernel::SecretRef;

#[test]
fn a_configured_reference_resolves_sealed_and_describes_without_telling() {
    let mut custodian = Custodian::in_memory();
    let secret = format!("tok-{}", "9QmR3vXs".repeat(3));
    let reference = SecretRef::parse("secret:anthropic/api").unwrap();
    custodian
        .set(&reference, zeroize::Zeroizing::new(secret.clone()))
        .unwrap();

    let sealed = custodian.resolve(&reference).unwrap();
    assert_eq!(
        sealed.expose(),
        &secret,
        "redemption returns the real value"
    );

    let described = format!("{:?}", custodian.describe(&reference));
    assert!(!described.contains(&secret));
}
