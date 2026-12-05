// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::event::Payload;

#[test]
fn a_line_that_names_neither_a_job_nor_a_commit_is_refused() {
    assert!(Payload::empty().read::<CheckpointCommitted>().is_err());
}
