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

use super::tests::{Place, view_record};
use crate::views::Views;
use kernel::{Address, EventKind, RunId};

#[test]
fn a_city_of_eight_thousand_runs_answers_in_a_bounded_view() {
    const RUNS: u64 = 8_000;
    let dir = tempfile::tempdir().unwrap();
    let mut views = Views::new(dir.path());
    let room = Address::parse("lab/room1").unwrap();
    let run_of = |i: u64| RunId::from_bytes(u128::from(i + 1).to_be_bytes());
    for i in 0..RUNS {
        let mut opened = serde_json::Map::new();
        opened.insert("task".to_owned(), serde_json::Value::from("a task"));
        opened.insert("goal".to_owned(), serde_json::Value::from("a goal"));
        let mut closed = serde_json::Map::new();
        closed.insert("completion".to_owned(), serde_json::Value::from("done"));
        let (start, end) = (2 * i + 1, 2 * i + 2);
        views
            .apply(&view_record(
                Place {
                    seq: start,
                    run: run_of(i),
                },
                EventKind::RunStarted,
                &room,
                opened,
            ))
            .unwrap();
        views
            .apply(&view_record(
                Place {
                    seq: end,
                    run: run_of(i),
                },
                EventKind::RunFrozen,
                &room,
                closed,
            ))
            .unwrap();
    }

    let answer = views.answer(&wire::Query::CityView);
    let bytes = serde_json::to_vec(&answer).unwrap().len();
    let wire::Answer::City(city) = answer else {
        panic!("CityView answers with a city");
    };
    let recent = u64::try_from(storage::RECENT_FROZEN).unwrap();
    let listed: Vec<RunId> = city.runs.iter().map(|r| r.run).collect();
    let newest: Vec<RunId> = (RUNS - recent..RUNS).map(run_of).collect();
    assert!(bytes <= 16 * 1024, "city_view is {bytes} bytes");
    assert_eq!((listed, city.active, city.frozen), (newest, 0, RUNS));
}

#[test]
fn a_cost_view_of_eight_thousand_billed_runs_names_the_top_few() {
    const RUNS: u64 = 8_000;
    let dir = tempfile::tempdir().unwrap();
    let mut views = Views::new(dir.path());
    let room = Address::parse("lab/room1").unwrap();
    let run_of = |i: u64| RunId::from_bytes(u128::from(i + 1).to_be_bytes());
    let billed = |micros: u64| {
        let mut data = serde_json::Map::new();
        data.insert(
            "billed_usd_micros".to_owned(),
            serde_json::Value::from(micros),
        );
        data
    };
    let mut seq = 0;
    let mut fold = |run: RunId, kind: EventKind, data| {
        seq += 1;
        views
            .apply(&view_record(Place { seq, run }, kind, &room, data))
            .unwrap();
    };
    for i in 0..=RUNS {
        fold(run_of(i), EventKind::RunStarted, serde_json::Map::new());
        let micros = if i == RUNS { 1 } else { i + 1 };
        fold(run_of(i), EventKind::ModelReturned, billed(micros));
        if i < RUNS {
            fold(run_of(i), EventKind::RunFrozen, serde_json::Map::new());
        }
    }

    let wire::Answer::Cost(cost) = views.answer(&wire::Query::CostView) else {
        panic!("CostView answers with a cost");
    };
    let top = u64::try_from(super::answering::TOP_BILLED).unwrap();
    let mut named: Vec<(String, u64)> = (RUNS - top..=RUNS)
        .map(|i| (run_of(i).to_string(), if i == RUNS { 1 } else { i + 1 }))
        .collect();
    named.sort();
    let listed: Vec<(String, u64)> = cost
        .by_run
        .iter()
        .map(|(run, usd)| (run.clone(), usd.get()))
        .collect();
    assert_eq!(
        (listed, cost.total.get()),
        (named, RUNS * (RUNS + 1) / 2 + 1)
    );
}

#[test]
fn an_evicted_run_still_answers_its_run_view() {
    use kernel::Ledger;
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let room = Address::parse("lab/room1").unwrap();
    let run_of = |i: u64| RunId::from_bytes(u128::from(i + 1).to_be_bytes());
    let mut ledger = storage::JsonlLedger::open(&report.ledger_dir, kernel::TimeMs::new(9))
        .unwrap()
        .0;
    let recent = u64::try_from(storage::RECENT_FROZEN).unwrap();
    for i in 0..=recent {
        let opened = serde_json::json!({ "task": "a task", "goal": "a goal" });
        let closed = serde_json::json!({ "completion": "done" });
        for (kind, data) in [
            (EventKind::RunStarted, opened),
            (EventKind::RunFrozen, closed),
        ] {
            ledger
                .append(kernel::EventDraft {
                    run: run_of(i),
                    t: kernel::TimeMs::new(1_000 + i),
                    who: "city".to_owned(),
                    addr: Some(room.clone()),
                    kind,
                    data: kernel::Payload::new(data.as_object().unwrap().clone()).unwrap(),
                    ig: false,
                })
                .unwrap();
        }
    }
    drop(ledger);

    let mut views = Views::rebuild(&report.ledger_dir).unwrap();
    let wire::Answer::City(city) = views.answer(&wire::Query::CityView) else {
        panic!("CityView answers with a city");
    };
    assert!(city.runs.iter().all(|r| r.run != run_of(0)));
    let wire::Answer::Run(Some(summary)) = views.answer(&wire::Query::RunView { run: run_of(0) })
    else {
        panic!("an evicted run is still a run the city holds");
    };
    assert_eq!(
        (
            summary.frozen,
            summary.last_kind,
            summary.addr,
            summary.started
        ),
        (
            true,
            EventKind::RunFrozen,
            Some(room),
            Some(kernel::TimeMs::new(1_000))
        )
    );
}

fn a_city_whose_first_billed_run_was_evicted(root: &std::path::Path) -> Views {
    use kernel::Ledger;
    let report = crate::worker::fixture::init_city(root).unwrap();
    let room = Address::parse("lab/room1").unwrap();
    let mut ledger = storage::JsonlLedger::open(&report.ledger_dir, kernel::TimeMs::new(9))
        .unwrap()
        .0;
    let recent = u64::try_from(storage::RECENT_FROZEN).unwrap();
    for i in 0..=recent {
        for (kind, data) in [
            (
                EventKind::RunStarted,
                serde_json::json!({ "task": "t", "goal": "g" }),
            ),
            (
                EventKind::ModelReturned,
                serde_json::json!({ "billed_usd_micros": 1_000 + i }),
            ),
            (
                EventKind::RunFrozen,
                serde_json::json!({ "completion": "done" }),
            ),
        ] {
            ledger
                .append(kernel::EventDraft {
                    run: billed_run(i),
                    t: kernel::TimeMs::new(1_000 + i),
                    who: "city".to_owned(),
                    addr: Some(room.clone()),
                    kind,
                    data: kernel::Payload::new(data.as_object().unwrap().clone()).unwrap(),
                    ig: false,
                })
                .unwrap();
        }
    }
    drop(ledger);
    Views::rebuild(&report.ledger_dir).unwrap()
}

fn billed_run(i: u64) -> RunId {
    RunId::from_bytes(u128::from(i + 1).to_be_bytes())
}

#[test]
fn an_evicted_run_still_answers_what_it_cost() {
    let dir = tempfile::tempdir().unwrap();
    let mut views = a_city_whose_first_billed_run_was_evicted(dir.path());
    let never = RunId::from_bytes([0xee; 16]);
    let asked = wire::Query::RunCosts {
        runs: vec![billed_run(0), never],
    };
    assert_eq!(
        views.answer(&asked),
        wire::Answer::RunCosts(wire::RunCostsAnswer {
            asked: vec![billed_run(0), never],
            runs: vec![
                (billed_run(0), kernel::UsdMicros::new(1_000)),
                (never, kernel::UsdMicros::default()),
            ],
        })
    );
}

#[test]
fn the_attribution_holds_only_the_runs_the_hot_view_holds() {
    let dir = tempfile::tempdir().unwrap();
    let mut views = a_city_whose_first_billed_run_was_evicted(dir.path());
    let recent = u64::try_from(storage::RECENT_FROZEN).unwrap();
    let billed: u64 = (0..=recent).map(|i| 1_000 + i).sum();
    let report = views.attribution.report();
    assert_eq!(
        (
            views.attribution.billed_to(&billed_run(0)),
            report.by_run.len(),
            report.total
        ),
        (None, storage::RECENT_FROZEN, kernel::UsdMicros::new(billed))
    );
    let asked = wire::Query::RunCosts {
        runs: vec![billed_run(0)],
    };
    assert_eq!(
        views.answer(&asked),
        wire::Answer::RunCosts(wire::RunCostsAnswer {
            asked: vec![billed_run(0)],
            runs: vec![(billed_run(0), kernel::UsdMicros::new(1_000))],
        })
    );
}

#[test]
fn an_interruption_keeps_its_own_line_in_live_replayed_and_restored_results() {
    use kernel::{Ledger, TimeMs, event::record::RunFrozen};
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let room = Address::parse("lab/room1").unwrap();
    let run = RunId::from_bytes([7; 16]);
    let mut ledger = storage::JsonlLedger::open(&report.ledger_dir, TimeMs::new(1))
        .unwrap()
        .0;
    let mut live = Views::new(dir.path());
    let mut stopped = kernel::Seq::new(0);
    for (kind, t, data) in [
        (
            EventKind::RunStarted,
            10,
            serde_json::json!({"task":"review", "goal":""}),
        ),
        (
            EventKind::ModelCalled,
            100,
            serde_json::json!({"model":"test", "segments":[]}),
        ),
        (
            EventKind::RunFrozen,
            8000,
            serde_json::to_value(RunFrozen::lost()).unwrap(),
        ),
        (
            EventKind::PrOpened,
            9000,
            serde_json::json!({"branch":"review"}),
        ),
    ] {
        let draft = kernel::EventDraft {
            run,
            t: TimeMs::new(t),
            who: "city".to_owned(),
            addr: Some(room.clone()),
            kind,
            data: kernel::Payload::new(data.as_object().unwrap().clone()).unwrap(),
            ig: false,
        };
        let written = ledger.append(draft.clone()).unwrap();
        let record =
            kernel::EventRecord::from_draft(draft, written.seq(), kernel::B3Hash::digest(b"prev"));
        live.apply(&record).unwrap();
        if kind == EventKind::RunFrozen {
            stopped = record.seq();
        }
    }
    drop(ledger);
    let mut restored = Views::decode(dir.path(), &live.encode().unwrap()).unwrap();
    let mut replayed = Views::rebuild(&report.ledger_dir).unwrap();
    for views in [&mut live, &mut restored, &mut replayed] {
        let wire::Answer::City(city) = views.answer(&wire::Query::CityView) else {
            panic!("CityView answers with a city");
        };
        let summary = city.runs.iter().find(|row| row.run == run).unwrap();
        assert_eq!(
            serde_json::to_value(summary).unwrap()["outcome"],
            serde_json::json!({
                "at": 8000, "seq": stopped, "cause": "process_died", "failed": false
            })
        );
    }
    let wire::Answer::Rounds(answer) = replayed.answer(&wire::Query::Rounds { run }) else {
        panic!("Rounds answers with rounds");
    };
    assert_eq!(
        serde_json::to_value(answer.closing).unwrap()["cause"],
        "process_died"
    );
}

#[test]
fn an_evicted_runs_bill_and_result_cannot_see_an_unpublished_tail() {
    use kernel::Ledger;

    let dir = tempfile::tempdir().unwrap();
    let views = a_city_whose_first_billed_run_was_evicted(dir.path());
    let run = billed_run(0);
    let query = wire::Query::RunView { run };
    let first = views.prepare(&query).finish();
    let (as_of, deferred) = views.prepare_at(&query);
    let ledger_dir = kernel::layout::CityLayout::new(dir.path()).ledger();
    let mut ledger = storage::JsonlLedger::open(&ledger_dir, kernel::TimeMs::new(1))
        .unwrap()
        .0;
    let tail = ledger
        .append(kernel::EventDraft {
            run,
            t: kernel::TimeMs::new(3_000),
            who: "city".to_owned(),
            addr: Some(Address::parse("lab/room1").unwrap()),
            kind: EventKind::ModelReturned,
            data: kernel::Payload::of(&serde_json::json!({"billed_usd_micros":25})).unwrap(),
            ig: false,
        })
        .unwrap()
        .seq();
    assert_eq!(tail, as_of);
    drop(ledger);
    let old_cost = views.billed_to(run).unwrap();
    let fresh = Views::rebuild(&ledger_dir).unwrap();
    assert_eq!(fresh.billed_to(run).unwrap(), kernel::UsdMicros::new(1_025));
    assert_ne!(fresh.prepare(&query).finish(), first);
    assert_eq!(
        (old_cost, deferred.finish()),
        (kernel::UsdMicros::new(1_000), first)
    );
}

#[test]
fn the_same_result_proof_survives_a_snapshot_replay_and_eviction() {
    use kernel::{EventDraft, EventRecord, Ledger, Payload, TimeMs};
    use serde_json::json;
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let room = Address::parse("lab/room1").unwrap();
    let run = RunId::from_bytes([49; 16]);
    let mut ledger = storage::JsonlLedger::open(&report.ledger_dir, TimeMs::new(1))
        .unwrap()
        .0;
    let mut live = Views::new(dir.path());
    let mut add = |views: &mut Views, id, kind, data: serde_json::Value| {
        let draft = EventDraft {
            run: id,
            t: TimeMs::new(99),
            who: "city".to_owned(),
            addr: Some(room.clone()),
            kind,
            data: Payload::new(data.as_object().unwrap().clone()).unwrap(),
            ig: false,
        };
        let seq = ledger.append(draft.clone()).unwrap().seq();
        let record = EventRecord::from_draft(draft, seq, kernel::B3Hash::digest(b"prev"));
        views.apply(&record).unwrap();
        seq
    };
    let oid = "1".repeat(40);
    let first = add(
        &mut live,
        run,
        EventKind::CheckpointCommitted,
        json!({"oid":oid}),
    );
    add(
        &mut live,
        run,
        EventKind::RunStarted,
        json!({"task":"check links"}),
    );
    let called = add(
        &mut live,
        run,
        EventKind::ToolCalled,
        json!({"name":"exec","id":"test-id","args":{"check":oid,"command":"private cmd"}}),
    );
    let mut resumed = Views::decode(dir.path(), &live.encode().unwrap()).unwrap();
    let answered = add(
        &mut resumed,
        run,
        EventKind::ToolResult,
        json!({"name":"exec","tool_use_id":"test-id","result":{"check":oid,"exit_code":7,"stdout":"private output"}}),
    );
    add(
        &mut resumed,
        run,
        EventKind::RunFrozen,
        json!({"completion":"done","evidence":[{"seq":answered,"kind":"tool_result"}]}),
    );
    let last = add(
        &mut resumed,
        run,
        EventKind::CheckpointCommitted,
        json!({"oid":oid,"files":[]}),
    );
    let wire::Answer::City(city) = resumed.answer(&wire::Query::CityView) else {
        panic!("missing city");
    };
    let held = city.runs.iter().find(|row| row.run == run).unwrap();
    let proof = serde_json::to_value(held).unwrap();
    assert_eq!(
        proof["proof"],
        json!({
            "range":{"base":oid,"first":first,"head":oid,"last":last},
            "check":{"called":called,"answered":answered,"target":oid,"exit_code":7,"changed_after":false},
            "evidence":[{"seq":answered,"kind":"tool_result"}],
            "incomplete":false
        })
    );
    assert!(!proof.to_string().contains("private"));
    for at in 1..=storage::RECENT_FROZEN {
        let other = RunId::from_bytes(u128::try_from(at).unwrap().to_be_bytes());
        add(
            &mut resumed,
            other,
            EventKind::RunStarted,
            json!({"task":"later"}),
        );
        add(
            &mut resumed,
            other,
            EventKind::RunFrozen,
            json!({"completion":"cancelled"}),
        );
    }
    drop(ledger);
    let mut replayed = Views::rebuild(&report.ledger_dir).unwrap();
    let wire::Answer::City(after) = replayed.answer(&wire::Query::CityView) else {
        panic!("missing city");
    };
    assert!(after.runs.iter().all(|row| row.run != run));
    let wire::Answer::Run(Some(recalled)) = replayed.answer(&wire::Query::RunView { run }) else {
        panic!("missing old run");
    };
    assert_eq!(*recalled, *held);
}
