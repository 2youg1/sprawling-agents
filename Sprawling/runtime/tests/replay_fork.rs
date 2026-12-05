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

use kernel::{EventDraft, EventKind, Payload, RunId, Seq, TimeMs};
use runtime::{VerifiedLine, replay};
use storage::JsonlLedger;

fn draft(kind: EventKind, t: u64) -> EventDraft {
    EventDraft {
        run: RunId::from_bytes([3; 16]),
        t: TimeMs::new(t),
        who: "planner@lab.1".to_string(),
        addr: None,
        kind,
        data: Payload::empty(),
        ig: false,
    }
}

fn build_ledger(dir: &std::path::Path) -> Vec<Vec<u8>> {
    let (mut ledger, _) = JsonlLedger::open(dir, TimeMs::new(0)).unwrap();
    ledger
        .append_all(vec![
            draft(EventKind::CityInitialized, 1),
            draft(EventKind::RunStarted, 2),
            draft(EventKind::ToolCalled, 3),
            draft(EventKind::ToolResult, 4),
            draft(EventKind::RunFrozen, 5),
        ])
        .unwrap();
    ledger.read_raw_lines().unwrap()
}

#[test]
fn a2_replay_verifies_a_real_ledger_offline() {
    let dir = tempfile::tempdir().unwrap();
    let baseline = build_ledger(dir.path());

    let verified = replay::verify_ledger_dir(dir.path()).unwrap();
    assert_eq!(verified.raw_lines(), &baseline[..]);
    assert_eq!(verified.tail_seq(), Some(Seq::new(4)));
    assert_eq!(verified.lines().len(), 5);
    assert!(
        verified
            .lines()
            .iter()
            .all(|l| matches!(l, VerifiedLine::Known { .. }))
    );

    match &verified.lines()[2] {
        VerifiedLine::Known { record, echo } => {
            assert_eq!(echo.seq(), record.seq());
            assert_eq!(echo.kind(), EventKind::ToolCalled);
        }
        other => panic!("expected Known, got {other:?}"),
    }
}
