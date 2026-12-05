// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use super::*;

const JOB: &str = "[[job]]\nname = \"sweep\"\naddr = \"lab/room1\"\n\
                   task = \"sweep the roadmap\"\ngoal = \"every row has a status\"\n";

#[test]
fn a_job_that_states_two_cadences_is_refused_rather_than_ranked() {
    let err = Schedule::parse(&format!("{JOB}every = \"15m\"\ndaily = \"09:00\"\n")).unwrap_err();
    assert_eq!(err.code(), &AxCode::ConfigInvalid);
    assert!(err.subject().contains("two cadences"));
}
