// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::float_arithmetic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use super::*;
use crate::jsonl::JsonlLedger;
use kernel::ledger::chain_hash;
use kernel::{EventDraft, EventKind, EventRecord, GENESIS_PREV, Payload, RunId, Seq, TimeMs};
use std::path::Path;
fn plain() -> FaultPlan {
    FaultPlan {
        cut_at_op: None,
        cut_on_write: None,
        torn_tail: TornTail::None,
    }
}
fn cut_at(op: u64, torn: TornTail) -> FaultPlan {
    FaultPlan {
        cut_at_op: Some(op),
        cut_on_write: None,
        torn_tail: torn,
    }
}

fn draft(kind: EventKind, t: u64) -> EventDraft {
    EventDraft {
        run: RunId::CITY,
        t: TimeMs::new(t),
        who: "city".to_string(),
        addr: None,
        kind,
        data: Payload::empty(),
        ig: false,
    }
}
fn waves() -> Vec<Vec<EventDraft>> {
    vec![
        vec![
            draft(EventKind::CityInitialized, 1),
            draft(EventKind::BuildingCreated, 2),
        ],
        vec![draft(EventKind::RunStarted, 3)],
        vec![
            draft(EventKind::GateChecked, 4),
            draft(EventKind::RunFrozen, 5),
        ],
    ]
}
fn verify_chain(lines: &[Vec<u8>]) {
    let mut prev = GENESIS_PREV;
    for (i, line) in lines.iter().enumerate() {
        let record = EventRecord::parse_line(line).unwrap();
        assert_eq!(record.prev(), prev, "prev broken at line {i}");
        assert_eq!(record.seq(), Seq::new(u64::try_from(i).unwrap()));
        prev = chain_hash(line);
    }
}

#[test]
fn power_cut_matrix_over_every_op_keeps_acknowledged_waves() {
    let dir = Path::new("city/ledger");

    let fs = FaultFs::new(plain());
    let (mut ledger, _) =
        JsonlLedger::open_with(Box::new(fs.clone()), dir, TimeMs::new(0)).expect("clean open");
    let mut cumulative: Vec<usize> = Vec::new();
    for wave in waves() {
        ledger.append_all(wave).expect("clean append");
        cumulative.push(ledger.read_raw_lines().unwrap().len());
    }
    let baseline = ledger.read_raw_lines().unwrap();
    let total_ops = fs.op_count();
    drop(ledger);

    for torn in [TornTail::None, TornTail::KeepBytes(7)] {
        for cut in 1..=total_ops {
            let fs = FaultFs::new(cut_at(cut, torn));
            let mut acknowledged = 0usize;
            if let Ok((mut ledger, _)) =
                JsonlLedger::open_with(Box::new(fs.clone()), dir, TimeMs::new(0))
            {
                for wave in waves() {
                    match ledger.append_all(wave) {
                        Ok(_) => {
                            acknowledged = ledger
                                .read_raw_lines()
                                .map(|l| l.len())
                                .unwrap_or(acknowledged)
                        }
                        Err(_) => break,
                    }
                }
            }

            let reopened = match JsonlLedger::open_with(Box::new(fs.clone()), dir, TimeMs::new(99))
            {
                Ok((ledger, _)) => ledger,
                Err(_) => {
                    let (ledger, _) =
                        JsonlLedger::open_with(Box::new(fs.clone()), dir, TimeMs::new(99))
                            .unwrap_or_else(|e| {
                                panic!("second reopen after cut {cut} ({torn:?}): {e}")
                            });
                    ledger
                }
            };
            let lines = reopened.read_raw_lines().unwrap();
            verify_chain(&lines);
            let survivors: Vec<&Vec<u8>> = lines
                .iter()
                .filter(|l| EventRecord::parse_line(l).unwrap().kind() != EventKind::LogTruncated)
                .collect();
            assert!(
                survivors.len() >= acknowledged,
                "cut {cut} ({torn:?}): acknowledged waves must survive"
            );
            for (mine, original) in survivors.iter().zip(baseline.iter()) {
                assert_eq!(
                    *mine, original,
                    "cut {cut} ({torn:?}): survivors must be a byte-exact prefix"
                );
            }
        }
    }
}
