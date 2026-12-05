// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::error::StorageError;
use kernel::ledger::chain_hash;
use kernel::{
    AxCode, EventDraft, EventKind, EventRecord, GENESIS_PREV, Payload, RunId, Seq, TimeMs,
};
use std::fs;
use std::path::Path;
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
fn verify_chain(lines: &[Vec<u8>]) {
    let mut prev = GENESIS_PREV;
    for (i, line) in lines.iter().enumerate() {
        let record = EventRecord::parse_line(line).unwrap();
        assert_eq!(record.prev(), prev, "prev broken at line {i}");
        assert_eq!(record.seq(), Seq::new(u64::try_from(i).unwrap()));
        prev = chain_hash(line);
    }
}

#[cfg(feature = "conformance")]
#[test]
fn torn_tail_recovers_to_longest_valid_prefix_plus_log_truncated() {
    let dir = tempfile::tempdir().unwrap();
    let (mut ledger, _) = JsonlLedger::open(dir.path(), TimeMs::new(0)).unwrap();
    ledger
        .append_all(vec![
            draft(EventKind::CityInitialized, 1),
            draft(EventKind::BuildingCreated, 2),
            draft(EventKind::RunStarted, 3),
        ])
        .unwrap();
    let seg = only_segment(dir.path());
    drop(ledger);

    let bytes = fs::read(&seg).unwrap();
    let cut = bytes.len() - 17;
    fs::write(&seg, &bytes[..cut]).unwrap();

    let (reopened, report) = JsonlLedger::open(dir.path(), TimeMs::new(77)).unwrap();
    let recovery = report.recovered.expect("must report the truncation");
    assert!(recovery.dropped_bytes > 0);
    let lines = reopened.read_raw_lines().unwrap();
    assert_eq!(lines.len(), 3, "two survivors plus log_truncated");
    verify_chain(&lines);
    let last = EventRecord::parse_line(&lines[2]).unwrap();
    assert_eq!(last.kind(), EventKind::LogTruncated);
    assert_eq!(last.t(), TimeMs::new(77), "time is the caller's parameter");
    assert_eq!(
        last.who(),
        kernel::event::Who::City.as_str(),
        "opening the ledger is the city's own work, and the actor vocabulary has \
         one home"
    );
}

#[test]
fn higher_version_fixture_is_refused_with_direction_and_path() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("Tools/fixtures")
        .join("ledger-ahead");
    let segment = "ledger-00000000000000000000.jsonl";
    let before = fs::read(fixture.join(segment)).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let copy = scratch.path().join("ledger-ahead");
    fs::create_dir(&copy).unwrap();
    fs::copy(fixture.join(segment), copy.join(segment)).unwrap();

    let outcome = JsonlLedger::open(&copy, TimeMs::new(0));
    let err = outcome.err().expect("a newer fixture must refuse to open");
    match &err {
        StorageError::VersionAhead { path, v } => {
            assert_eq!(*v, 4294967296);
            assert!(path.to_string_lossy().contains("ledger-ahead"));
        }
        other => panic!("expected VersionAhead, got {other:?}"),
    }
    let ax = err.into_ax();
    assert_eq!(ax.code(), &AxCode::LogVersionUnsupported);
    assert!(ax.to_string().contains("newer"), "direction must be spoken");

    let after = fs::read(copy.join(segment)).unwrap();
    assert_eq!(before, after, "browsing must never rewrite (A16)");
    assert!(
        !fixture.with_extension("lock").exists(),
        "a test must not write into the source tree"
    );
}

fn only_segment(dir: &Path) -> std::path::PathBuf {
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    assert_eq!(files.len(), 1);
    files.remove(0)
}

#[test]
fn a_second_writer_of_a_city_is_refused_until_the_first_lets_go() {
    let city = tempfile::tempdir().unwrap();
    let dir = kernel::layout::CityLayout::new(city.path()).ledger();
    let (mut first, _) = JsonlLedger::open(&dir, TimeMs::new(0)).unwrap();
    first
        .append_all(vec![draft(EventKind::CityInitialized, 0)])
        .unwrap();

    let second = JsonlLedger::open(&dir, TimeMs::new(1))
        .err()
        .map(|refused| refused.into_ax().code().as_str());
    assert_eq!(
        second,
        Some("E_LEDGER_HELD"),
        "a second writer opened a city whose ledger another writer holds"
    );

    drop(first);
    let (reopened, _) = JsonlLedger::open(&dir, TimeMs::new(2)).unwrap();
    assert_eq!(
        reopened.position(),
        Seq::new(1),
        "the refusal wrote nothing"
    );
}

#[test]
fn an_ignorable_line_from_a_newer_vocabulary_is_kept_and_chained() {
    let dir = tempfile::tempdir().unwrap();
    let (mut ledger, _) = JsonlLedger::open(dir.path(), TimeMs::new(0)).unwrap();
    ledger
        .append_all(vec![draft(EventKind::CityInitialized, 1)])
        .unwrap();
    let genesis = ledger.read_raw_lines().unwrap().remove(0);
    drop(ledger);
    let future = format!(
        "{{\"v\":1,\"run\":\"00000000-0000-0000-0000-000000000000\",\"seq\":1,\
         \"prev\":\"{}\",\"t\":0,\"who\":\"city\",\"kind\":\"kind_from_the_future\",\
         \"data\":{{}},\"ig\":true}}\n",
        chain_hash(&genesis)
    );
    let segment = only_segment(dir.path());
    let mut bytes = fs::read(&segment).unwrap();
    bytes.extend_from_slice(future.as_bytes());
    fs::write(&segment, &bytes).unwrap();

    let (mut reopened, report) = JsonlLedger::open(dir.path(), TimeMs::new(9)).unwrap();
    assert!(
        report.recovered.is_none(),
        "a lawful line is not tail damage"
    );
    assert_eq!(reopened.position(), Seq::new(2));
    reopened
        .append_all(vec![draft(EventKind::RunStarted, 3)])
        .unwrap();
    assert_eq!(reopened.read_raw_lines().unwrap().len(), 3);
}
