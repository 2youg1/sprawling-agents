// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use kernel::{B3Hash, EventDraft, EventKind, EventRecord, Payload, RunId, Seq, TimeMs};
use std::path::Path;
fn write_ledger(dir: &Path, count: u64) -> Vec<Vec<u8>> {
    write_ledger_rolling(dir, count, count.max(1))
}

fn write_ledger_rolling(dir: &Path, count: u64, per_segment: u64) -> Vec<Vec<u8>> {
    let run = RunId::from_bytes([7u8; 16]);
    let mut lines = Vec::new();
    let mut blob = Vec::new();
    let mut first_seq = 0u64;
    let mut prev = B3Hash::digest(b"");
    for i in 0..count {
        let draft = EventDraft {
            run,
            t: TimeMs::new(i),
            who: "tester".to_owned(),
            addr: None,
            kind: EventKind::RunStarted,
            data: Payload::new(serde_json::Map::new()).unwrap(),
            ig: false,
        };
        let record = EventRecord::from_draft(draft, Seq::new(i), prev);
        let line = record.canonical_line().unwrap();
        prev = B3Hash::digest(&line);
        blob.extend_from_slice(&line);
        blob.push(b'\n');
        lines.push(line);
        let next = i.saturating_add(1);
        if next.checked_rem(per_segment) == Some(0) && next < count {
            std::fs::write(dir.join(format!("ledger-{first_seq:020}.jsonl")), &blob).unwrap();
            blob.clear();
            first_seq = next;
        }
    }
    std::fs::write(dir.join(format!("ledger-{first_seq:020}.jsonl")), &blob).unwrap();
    lines
}

#[test]
fn a_refresh_reads_the_appended_tail_rather_than_the_segment() {
    let tmp = tempfile::tempdir().unwrap();
    let before = write_ledger(tmp.path(), 400);
    let mut index = LedgerIndex::rebuild(tmp.path()).unwrap();
    let path = tmp.path().join("ledger-00000000000000000000.jsonl");
    let segment_bytes = std::fs::metadata(&path).unwrap().len();

    assert_eq!(index.refresh(tmp.path()).unwrap(), Refreshed::Unchanged);

    let after = write_ledger(tmp.path(), 401);
    let appended = u64::try_from(
        after
            .get(400)
            .map(|line| line.len().saturating_add(1))
            .unwrap(),
    )
    .unwrap();
    let cost = index.refresh(tmp.path()).unwrap();
    assert_eq!(
        cost,
        Refreshed::Appended {
            bytes_read: appended
        },
        "one appended record costs one record's bytes, not {segment_bytes}"
    );
    assert!(
        appended.saturating_mul(10) < segment_bytes,
        "the fixture must be large enough for the two readings to differ"
    );
    eprintln!("index_refresh_read: {appended} B read, segment {segment_bytes} B");
    assert_eq!(index.len(), 401);
    assert_eq!(index.tail_seq(), Some(Seq::new(400)));

    let mut reader = index.reader(tmp.path());
    assert_eq!(
        &reader.line_at(Seq::new(0)).unwrap(),
        before.first().unwrap()
    );
    assert_eq!(
        &reader.line_at(Seq::new(400)).unwrap(),
        after.get(400).unwrap()
    );

    let bytes = std::fs::read(&path).unwrap();
    std::fs::write(&path, bytes.get(..bytes.len() / 2).unwrap()).unwrap();
    assert_eq!(index.refresh(tmp.path()).unwrap(), Refreshed::Rebuilt);
}

#[test]
fn a_refresh_stops_at_the_zero_tail_of_a_preallocated_segment() {
    use crate::fault_fs::{FaultFs, FaultPlan, TornTail};
    use crate::jsonl::{FIRST_WINDOW_BYTES, JsonlLedger};
    use crate::vfs::Vfs as _;

    let roll: u64 = 1024 * 1024;
    let fs = FaultFs::new(FaultPlan {
        cut_at_op: None,
        cut_on_write: None,
        torn_tail: TornTail::KeepBytes(0),
    });
    let dir = Path::new("ledger");
    let draft = |t: u64| EventDraft {
        run: RunId::CITY,
        t: TimeMs::new(t),
        who: "city".to_owned(),
        addr: None,
        kind: EventKind::GateChecked,
        data: Payload::empty(),
        ig: false,
    };
    let (mut ledger, _) = JsonlLedger::open_preallocated(fs.clone(), dir, TimeMs::new(0)).unwrap();
    ledger.set_roll_bytes_for_test(roll);
    ledger.append_all((0..3).map(draft).collect()).unwrap();
    let mut index = LedgerIndex {
        folded: super::scan(&fs, dir).unwrap(),
        vfs: std::sync::Mutex::new(Box::new(fs.clone())),
    };

    ledger.append_all(vec![draft(3)]).unwrap();
    let arrived = index.refresh(dir).unwrap();
    let idle = index.refresh(dir).unwrap();
    let segment = dir.join("ledger-00000000000000000000.jsonl");
    assert_eq!(
        (arrived, idle, index.len(), fs.size(&segment).unwrap()),
        (
            Refreshed::Appended {
                bytes_read: FIRST_WINDOW_BYTES
            },
            Refreshed::Appended {
                bytes_read: FIRST_WINDOW_BYTES
            },
            4,
            roll
        )
    );
}

#[test]
fn a_segment_that_vanished_rebuilds_the_index() {
    let tmp = tempfile::tempdir().unwrap();
    write_ledger_rolling(tmp.path(), 6, 3);
    let mut index = LedgerIndex::rebuild(tmp.path()).unwrap();
    std::fs::remove_file(tmp.path().join("ledger-00000000000000000003.jsonl")).unwrap();
    assert_eq!(
        (
            index.refresh(tmp.path()).unwrap(),
            index.len(),
            index.tail_seq()
        ),
        (Refreshed::Rebuilt, 3, Some(Seq::new(2)))
    );
}
