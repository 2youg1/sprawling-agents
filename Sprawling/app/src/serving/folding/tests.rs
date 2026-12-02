// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

mod instruments;

use std::sync::{Arc, mpsc};
use std::time::Duration;

use kernel::{EventDraft, EventKind, EventRecord, Payload, RunId, TimeMs};

use super::{
    Broadcast, CUT_WAITS_ABOVE, Cadence, Copies, Fold, Folded, Previous, Reserve, ViewPublication,
    fold_batch, spawn_folding,
};
use crate::assembly::init_city;
use crate::serving::standing::monotonic_now;
use accounting::person::CorePriority;
use accounting::views::Views;
use accounting::views::snapshot::start::{FoldStart, start};

#[test]
fn a_reader_holding_the_views_holds_up_neither_the_writer_nor_the_fold() {
    let dir = tempfile::tempdir().unwrap();
    let report = init_city(dir.path()).unwrap();
    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let mut baseline = verified.raw_lines().iter();
    let genesis = EventRecord::parse_line(baseline.next().unwrap()).unwrap();
    let next = EventRecord::parse_line(baseline.next().unwrap()).unwrap();
    let unfolded = Views::new(dir.path());
    let spare = unfolded.twin().unwrap();
    let views = Arc::new(ViewPublication::new(unfolded));
    let (to_clients, mut heard) = tokio::sync::broadcast::channel(8);
    let head = Arc::new(wire::LedgerHead::default());
    let broadcast = Broadcast {
        to_clients,
        head: Arc::clone(&head),
    };
    let copies = Copies {
        published: Arc::clone(&views),
        spare,
    };
    let mut folding =
        spawn_folding(copies, broadcast, CorePriority::Raised, monotonic_now).unwrap();

    let reader = views.snapshot();
    let (written, returned) = mpsc::channel();
    let sent = genesis.clone();
    let writer = std::thread::spawn(move || {
        (folding.observer)(&sent);
        written.send(()).unwrap();
        folding
    });
    let waited = returned.recv_timeout(Duration::from_secs(2));
    let heard_while_held = heard_within(&mut heard, Duration::from_secs(2));
    let mut folding = writer.join().unwrap();
    (folding.observer)(&next);
    let second_while_held = heard_within(&mut heard, Duration::from_secs(2));
    let published_while_held = views.answer(&wire::Query::CityView);
    drop(reader);
    assert_eq!(
        (waited, heard_while_held, second_while_held),
        (Ok(()), Some(genesis.clone()), Some(next.clone())),
        "both published batches must reach the client while an earlier snapshot is held"
    );

    drop((
        folding.observer,
        folding.machine,
        folding.lend,
        folding.keep_slices,
    ));
    folding.thread.join().unwrap();
    assert_eq!(head.read(), Some(next.seq()));
    let mut folded_here = Views::new(dir.path());
    folded_here.apply(&genesis).unwrap();
    folded_here.apply(&next).unwrap();
    let city = wire::Query::CityView;
    let (as_of, answered) = published_while_held;
    assert_eq!(
        (as_of, answered.unwrap()),
        (
            next.seq().next().unwrap(),
            folded_here.prepare(&city).finish()
        )
    );
}

#[test]
fn three_views_wait_for_a_release_and_shutdown_needs_no_spare() {
    let dir = tempfile::tempdir().unwrap();
    let report = init_city(dir.path()).unwrap();
    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let records: Vec<_> = verified
        .raw_lines()
        .iter()
        .take(3)
        .map(|line| EventRecord::parse_line(line).unwrap())
        .collect();
    let unfolded = Views::new(dir.path());
    let spare = unfolded.twin().unwrap();
    let views = Arc::new(ViewPublication::new(unfolded));
    let (to_clients, mut heard) = tokio::sync::broadcast::channel(8);
    let head = Arc::new(wire::LedgerHead::default());
    let copies = Copies {
        published: Arc::clone(&views),
        spare,
    };
    let broadcast = Broadcast {
        to_clients,
        head: Arc::clone(&head),
    };
    let mut folding =
        spawn_folding(copies, broadcast, CorePriority::Normal, monotonic_now).unwrap();

    let oldest = views.snapshot();
    (folding.observer)(&records[0]);
    let first = heard_within(&mut heard, Duration::from_secs(2));
    let middle = views.snapshot();
    (folding.observer)(&records[1]);
    let second = heard_within(&mut heard, Duration::from_secs(2));
    (folding.observer)(&records[2]);
    let before_return = heard_within(&mut heard, Duration::from_millis(100));
    drop(oldest);
    let after_return = heard_within(&mut heard, Duration::from_secs(2));

    let (closed, finished) = mpsc::channel();
    drop((
        folding.observer,
        folding.machine,
        folding.lend,
        folding.keep_slices,
    ));
    let joiner = std::thread::spawn(move || {
        folding.thread.join().unwrap();
        closed.send(()).unwrap();
    });
    let closed_with_reader = finished.recv_timeout(Duration::from_secs(2));
    let old_head = middle.head();
    drop(middle);
    joiner.join().unwrap();

    assert_eq!(first, Some(records[0].clone()));
    assert_eq!(second, Some(records[1].clone()));
    assert_eq!(before_return, None);
    assert_eq!(after_return, Some(records[2].clone()));
    assert_eq!(old_head, Some(records[0].seq()));
    assert_eq!(head.read(), Some(records[2].seq()));
    assert_eq!(closed_with_reader, Ok(()));
}

#[test]
fn a_large_batch_releases_its_events_with_or_without_an_older_reader() {
    let dir = tempfile::tempdir().unwrap();
    let report = init_city(dir.path()).unwrap();
    let body = "z".repeat(1024 * 1024);
    let (mut ledger, _) = storage::JsonlLedger::open(&report.ledger_dir, TimeMs::new(1)).unwrap();
    ledger
        .append_all(vec![EventDraft {
            run: RunId::CITY,
            t: TimeMs::new(1),
            who: "city".to_owned(),
            addr: None,
            kind: EventKind::ToolResult,
            data: Payload::of(&serde_json::json!({
                "tool_use_id": "long-read", "name": "read", "result": {"text": body}
            }))
            .unwrap(),
            ig: false,
        }])
        .unwrap();
    let lines = ledger.read_raw_lines().unwrap();
    let record = EventRecord::parse_line(lines.last().unwrap()).unwrap();
    let next = record.seq().next().unwrap();
    let query = wire::Query::Metrics;
    for pin in [false, true] {
        let published = ViewPublication::new(Views::new(dir.path()));
        let reader = pin.then(|| published.snapshot());
        let vault = Arc::new(std::sync::Mutex::new(gateway::Custodian::in_memory()));
        let batch = vec![
            Fold::Lent(Arc::clone(&vault)),
            Fold::Committed(record.clone()),
        ];
        let mut working = Views::new(dir.path());
        assert!(matches!(fold_batch(&mut working, &batch), Folded::Clean));
        let previous = Previous::after_publication(published.publish(Arc::new(working)), batch);

        assert_eq!(Arc::strong_count(&vault), if pin { 2 } else { 3 });
        assert_eq!(published.answer(&query).0, next);
        let spare = previous.spare(&mut Reserve::default(), &published);
        assert_eq!(Arc::strong_count(&vault), 3);
        assert_eq!(spare.prepare_at(&query).0, next);
        drop(reader);
    }
}

#[test]
fn the_fold_thread_cuts_a_snapshot_a_later_read_resumes_from() {
    let dir = tempfile::tempdir().unwrap();
    let report = init_city(dir.path()).unwrap();
    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let records: Vec<EventRecord> = verified
        .raw_lines()
        .iter()
        .map(|line| EventRecord::parse_line(line).unwrap())
        .collect();
    let unfolded = Views::new(dir.path());
    let spare = unfolded.twin().unwrap();
    let copies = Copies {
        published: Arc::new(ViewPublication::new(unfolded)),
        spare,
    };
    let broadcast = Broadcast {
        to_clients: tokio::sync::broadcast::channel(8).0,
        head: Arc::new(wire::LedgerHead::default()),
    };
    let mut folding =
        spawn_folding(copies, broadcast, CorePriority::Normal, monotonic_now).unwrap();
    for record in &records {
        (folding.observer)(record);
    }
    drop((
        folding.observer,
        folding.machine,
        folding.lend,
        folding.keep_slices,
    ));
    folding.thread.join().unwrap();

    let resumed = start::<Views>(&report.ledger_dir).unwrap();
    assert_eq!(resumed.from, FoldStart::Resumed { tail: 0 });
}

#[allow(
    clippy::disallowed_methods,
    clippy::arithmetic_side_effects,
    reason = "test code: the patience is read off the wall clock"
)]
fn heard_within(
    heard: &mut tokio::sync::broadcast::Receiver<wire::Committed>,
    patience: Duration,
) -> Option<EventRecord> {
    let until = std::time::Instant::now() + patience;
    loop {
        if let Ok(committed) = heard.try_recv() {
            return Some(committed.record().clone());
        }
        if std::time::Instant::now() >= until {
            return None;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_cut_waits_while_the_fold_is_behind() {
    let dir = tempfile::tempdir().unwrap();
    let report = init_city(dir.path()).unwrap();
    let genesis = EventRecord::parse_line(
        storage::read_raw_lines_at(&report.ledger_dir)
            .unwrap()
            .first()
            .unwrap(),
    )
    .unwrap();
    let mut cadence = Cadence::default();
    cadence.folded(Duration::from_millis(1), Some(&genesis), Folded::Clean);

    assert_eq!(
        (
            cadence.due(CUT_WAITS_ABOVE + 1).map(|record| record.seq()),
            cadence.due(CUT_WAITS_ABOVE).map(|record| record.seq()),
        ),
        (None, Some(genesis.seq()))
    );
}
