// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn a_line_that_names_neither_a_job_nor_a_commit_is_refused() {
    assert!(Payload::empty().read::<CheckpointCommitted>().is_err());
}

#[test]
fn comparisons_require_one_kind_of_checkpoint_without_tightening_replay()
-> Result<(), crate::AxError> {
    let valid = format!("cas:b3-{}", "2".repeat(64));
    let oid = "ab".repeat(20);
    for job in [valid.as_str(), "invalid"] {
        let mixed = Payload::of(&serde_json::json!({"job": job, "oid": oid}))?;
        assert!(mixed.read::<CheckpointCommitted>().is_ok());
        assert_eq!(
            CheckpointCommitted::for_comparison(&mixed)
                .err()
                .map(|error| *error.code()),
            Some(AxCode::WireMismatch)
        );
    }
    for data in [
        serde_json::json!({"job": valid}),
        serde_json::json!({"oid": oid}),
        serde_json::json!({"oid": oid, "extra": true}),
    ] {
        let payload = Payload::of(&data)?;
        assert_eq!(
            CheckpointCommitted::for_comparison(&payload)?,
            payload.read::<CheckpointCommitted>()?
        );
    }
    Ok(())
}
