// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use kernel::EventKind;

#[test]
fn a_payload_without_segments_names_the_event_that_carries_them() {
    let err = rebuild_prefix(&serde_json::json!({}), &|_| None).unwrap_err();
    let expected = AxError::failure(
        AxCode::InvalidArgs,
        "rebuild prefix",
        "payload has no segments",
    )
    .with_recovery(format!(
        "replay a run whose `{}` line carries `segments`; a hand-written line cannot be rebuilt",
        serde_json::to_value(EventKind::PromptAssembled)
            .unwrap()
            .as_str()
            .unwrap()
    ));
    assert_eq!(err, expected);
}
