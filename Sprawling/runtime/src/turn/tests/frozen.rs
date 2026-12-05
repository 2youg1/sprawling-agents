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

use super::super::*;
use super::helpers::*;
use crate::conversation::Opening;

#[test]
fn a_prefix_whose_bytes_moved_is_refused_before_anything_is_assembled() {
    let mut ledger = TestLedger::new();
    let mut conversation = Conversation::new();
    conversation.push_task_lines(
        ("probe the city", "one probe"),
        Opening::FromJob,
        "the User",
        &[],
    );
    let drifted = crate::prefix::FrozenPrefix::assemble(
        crate::prefix::FrozenSegment::mislabelled(
            crate::prefix::SegmentSlot::City,
            b"c".to_vec(),
            B3Hash::digest(b"not the city"),
        ),
        crate::prefix::FrozenSegment::new(crate::prefix::SegmentSlot::Building, b"b".to_vec()),
        crate::prefix::FrozenSegment::new(crate::prefix::SegmentSlot::Resident, b"r".to_vec()),
        crate::prefix::FrozenSegment::new(crate::prefix::SegmentSlot::Run, b"j".to_vec()),
    )
    .unwrap();
    let turn = opened::<1>();
    let Err(refusal) = turn.assemble(
        Interrupt::None,
        &mut ledger,
        RunPrompt::new(&drifted, &mut PromptRecord::default()),
        &conversation,
        &[],
        &shape(),
    ) else {
        panic!("a prefix whose recorded hash no longer describes its bytes is refused");
    };
    assert_eq!(refusal.code(), &kernel::AxCode::CasCorrupt);
    assert!(
        refusal.recovery().contains("another address"),
        "the recovery names the way out: {}",
        refusal.recovery()
    );
    assert!(
        ledger.kinds().is_empty(),
        "the refusal happens before any line is written: {:?}",
        ledger.kinds()
    );
}
