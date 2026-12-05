// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::fixtures::*;
use super::*;
use crate::privacy::target::{RawValue, TaskState};

const TELEMETRY: PrivacyControl = PrivacyControl::DiagnosticData;
fn snapshots() -> impl proptest::strategy::Strategy<Value = Snapshot> {
    use proptest::prelude::*;
    prop_oneof![
        Just(Snapshot::Registry(RawValue::Absent)),
        (any::<u32>(), proptest::collection::vec(any::<u8>(), 0..512))
            .prop_map(|(kind, bytes)| Snapshot::Registry(RawValue::Present { kind, bytes })),
        Just(Snapshot::Task(TaskState::Absent)),
        any::<[u8; 32]>().prop_map(|definition_sha256| {
            Snapshot::Task(TaskState::Enabled { definition_sha256 })
        }),
        any::<[u8; 32]>().prop_map(|definition_sha256| {
            Snapshot::Task(TaskState::Disabled { definition_sha256 })
        }),
    ]
}

proptest::proptest! {
    #[test]
    fn intents_roundtrip_without_normalization(
        original in snapshots(),
        modified in snapshots(),
        key_existed in proptest::bool::ANY,
    ) {
        let before = Intent { key_existed, ..apply(1, TELEMETRY, original, modified) };
        let decoded: Line = serde_json::from_slice(&bytes(&[prepared(&before)])).unwrap();
        let Event::Prepared { intent } = decoded.event else {
            return Err(proptest::test_runner::TestCaseError::fail("not a prepared line"));
        };
        proptest::prop_assert_eq!(before, intent);
    }
}
