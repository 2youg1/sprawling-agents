// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "test code"
)]

use std::path::Path;

use super::Views;
use kernel::event::record::{FreezeCause, RunFrozen};
use kernel::{Address, EventDraft, EventKind, Ledger, Payload, RunId, Seq, TimeMs};
use serde_json::{Value, json};
use storage::JsonlLedger;

fn run(i: usize) -> RunId {
    RunId::from_bytes((u128::try_from(i).unwrap() + 1).to_be_bytes())
}

fn open(dir: &Path) -> JsonlLedger {
    JsonlLedger::open(dir, TimeMs::new(99)).unwrap().0
}

fn append(ledger: &mut JsonlLedger, i: usize, kind: EventKind, data: Value) -> Seq {
    ledger
        .append(EventDraft {
            run: run(i),
            t: TimeMs::new(100),
            who: "city".to_owned(),
            addr: Some(Address::parse("lab/room").unwrap()),
            kind,
            data: Payload::of(&data).unwrap(),
            ig: false,
        })
        .unwrap()
        .seq()
}

fn freeze(ledger: &mut JsonlLedger, i: usize) -> Seq {
    append(
        ledger,
        i,
        EventKind::RunStarted,
        json!({"task": format!("task {i}")}),
    );
    let closing = match i {
        0 => serde_json::to_value(RunFrozen::lost()).unwrap(),
        1 => json!({"completion":"cancelled"}),
        _ => json!({"completion":"done"}),
    };
    append(ledger, i, EventKind::RunFrozen, closing)
}

fn take(answer: wire::Answer) -> wire::PastRunsAnswer {
    let wire::Answer::PastRuns(page) = answer else {
        panic!("expected a result page, got {answer:?}");
    };
    *page
}

fn page(views: &Views, before: Seq, limit: u32) -> wire::PastRunsAnswer {
    take(
        views
            .prepare(&wire::Query::PastRuns { before, limit })
            .finish(),
    )
}

#[test]
fn past_runs_cross_the_hot_boundary_without_losing_a_late_checkpoint_or_an_interruption() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let limit = usize::try_from(wire::PAST_RUNS_MAX).unwrap();
    let total = storage::RECENT_FROZEN + limit + 1;
    let mut ledger = open(&report.ledger_dir);
    let closed: Vec<_> = (0..total).map(|i| freeze(&mut ledger, i)).collect();
    let tail = append(
        &mut ledger,
        0,
        EventKind::CheckpointCommitted,
        json!({"oid": "a".repeat(40)}),
    );
    append(
        &mut ledger,
        total,
        EventKind::RunStarted,
        json!({"task":"in progress"}),
    );
    drop(ledger);
    let mut views = Views::rebuild(&report.ledger_dir).unwrap();
    let wire::Answer::City(city) = views.answer(&wire::Query::CityView) else {
        panic!("missing city");
    };
    let before = city
        .runs
        .iter()
        .filter(|r| r.frozen)
        .map(|r| r.last_seq)
        .min()
        .unwrap();
    assert_eq!(before, closed[limit + 1]);
    let first = page(&views, before, u32::MAX);
    assert_eq!(first.before, before);
    assert_eq!(first.earlier, Some(closed[1]));
    assert_eq!(
        first.runs.iter().map(|r| r.run).collect::<Vec<_>>(),
        (1..=limit).rev().map(run).collect::<Vec<_>>()
    );
    assert_eq!(
        first.runs.last().unwrap().completion.as_deref(),
        Some("cancelled")
    );
    let restored = Views::decode(dir.path(), &views.encode().unwrap()).unwrap();
    assert_eq!(page(&restored, before, wire::PAST_RUNS_MAX), first);
    let second = page(&restored, first.earlier.unwrap(), 0);
    assert_eq!(second.runs.len(), 1);
    assert!(second.earlier.is_none());
    let last = &second.runs[0];
    assert_eq!(last.run, run(0));
    assert_eq!(last.task.as_deref(), Some("task 0"));
    assert_eq!(last.last_seq, tail);
    let stopped = last.outcome.as_ref().unwrap();
    assert_eq!(stopped.seq, closed[0]);
    assert_eq!(stopped.cause, Some(FreezeCause::ProcessDied));
    assert!(page(&restored, closed[0], 2).runs.is_empty());
    assert!(page(&restored, Seq::FIRST, 2).earlier.is_none());
    let exact = page(&views, closed[limit], wire::PAST_RUNS_MAX);
    assert_eq!(exact.runs.len(), limit);
    assert!(exact.earlier.is_none());
}

#[test]
fn past_runs_on_disk_after_a_read_was_prepared_stay_out_of_both_the_page_and_its_summaries() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let mut ledger = open(&report.ledger_dir);
    let first = freeze(&mut ledger, 0);
    drop(ledger);
    let views = Views::rebuild(&report.ledger_dir).unwrap();
    let before = Seq::new(u64::MAX);
    let prepared = views.prepare(&wire::Query::PastRuns { before, limit: 1 });
    let mut more = open(&report.ledger_dir);
    let last = append(
        &mut more,
        0,
        EventKind::CheckpointCommitted,
        json!({"oid":"a".repeat(40)}),
    );
    let next = freeze(&mut more, 1);
    drop(more);
    let old = take(prepared.finish());
    assert_eq!(old.runs.len(), 1);
    assert_eq!(old.runs[0].last_seq, first);
    assert!(old.earlier.is_none());
    let recent = Views::rebuild(&report.ledger_dir).unwrap();
    let now = page(&recent, before, 1);
    assert_eq!(now.earlier, Some(next));
    assert_eq!(now.runs[0].run, run(1));
    assert_eq!(page(&recent, next, 1).runs[0].last_seq, last);
}

#[test]
fn past_runs_do_not_report_an_empty_page_when_the_underlying_records_disappeared() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let mut ledger = open(&report.ledger_dir);
    let before = freeze(&mut ledger, 0).next().unwrap();
    drop(ledger);
    let views = Views::rebuild(&report.ledger_dir).unwrap();
    let read = views.prepare(&wire::Query::PastRuns { before, limit: 1 });
    std::fs::rename(&report.ledger_dir, dir.path().join("saved")).unwrap();
    std::fs::create_dir(&report.ledger_dir).unwrap();
    assert!(matches!(
        read.finish(),
        wire::Answer::Unavailable {
            reason: Some(_),
            ..
        }
    ));
}
