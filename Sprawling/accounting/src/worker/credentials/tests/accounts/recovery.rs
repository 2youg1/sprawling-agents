// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn every_account_failing_records_one_exhausted_refusal() {
    let mut rig = Rig::new(vec![rejected()], vec![spent()], unpaced());
    rig.dispatch();
    assert_eq!(rig.wire_accounts(), ["a", "b"]);
    assert_eq!(rig.watchdog(), ["switch b"]);
    let ends = rig
        .records("provider_degraded")
        .iter()
        .map(|line| {
            (
                line["data"]["code"].as_str().unwrap_or_default().to_owned(),
                line["data"]["subject"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        ends,
        [(
            "E_PROVIDER_ACCOUNTS_EXHAUSTED".to_owned(),
            "house: a E_PROVIDER Refused { status: 401 }; b E_PROVIDER Quota { status: 429 }"
                .to_owned()
        )]
    );
    assert!(
        rig.records("provider_degraded")
            .iter()
            .all(|line| !line.to_string().contains("secret:")),
        "the refusal names no reference"
    );
    assert_eq!(rig.bound(), None);
    rig.assert_keys_stay_in_the_vault();
}
