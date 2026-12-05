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

use super::super::*;
use crate::worker::fixture::*;
use crate::worker::*;

pub(super) fn asked(addr: &str) -> Assignment {
    Assignment {
        addr: Address::parse(addr).unwrap(),
        session: None,
        resume: None,
        pictures: Vec::new(),
        effort: None,
        difficulty: None,
        model: None,
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        parent: None,
        succession: None,
        taint: kernel::TaintSet::empty(),
        dispatched_by: kernel::event::Who::Person,
        origin: None,
    }
}

pub(super) fn history(ledger_dir: &std::path::Path) -> Vec<serde_json::Value> {
    runtime::replay::verify_ledger_dir(ledger_dir)
        .unwrap()
        .raw_lines()
        .iter()
        .map(|line| serde_json::from_slice(line).unwrap())
        .collect()
}

#[test]
fn two_dispatches_from_the_desk_drive_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    std::fs::create_dir_all(dir.path().join("lab").join("east")).unwrap();
    std::fs::create_dir_all(dir.path().join("lab").join("west")).unwrap();
    lay_rules(dir.path(), "lab", &ordinary_rules(""));
    std::fs::write(
        dir.path().join("lab").join(city::ROADMAP_FILE),
        PLAN_TWO_FREE_ROWS,
    )
    .unwrap();
    let (base_url, provider) = fake_openai(
        &["m-local"],
        vec![
            completion("east is done", None),
            completion("west is done", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();

    worker
        .dispatch_into_lane(
            asked("lab/east"),
            "fire the east kiln".to_owned(),
            "the east kiln is fired".to_owned(),
            Owing::asked(wire::Reply::nowhere()),
        )
        .unwrap();
    worker
        .dispatch_into_lane(
            asked("lab/west"),
            "fire the west kiln".to_owned(),
            "the west kiln is fired".to_owned(),
            Owing::asked(wire::Reply::nowhere()),
        )
        .unwrap();
    assert_eq!(
        worker.flight.in_flight(),
        2,
        "both drives are in the air before either is landed"
    );
    worker.land_the_rest().unwrap();
    drop(provider);

    let lines = history(&report.ledger_dir);
    let seqs: Vec<u64> = lines
        .iter()
        .map(|line| line["seq"].as_u64().unwrap())
        .collect();
    assert!(
        seqs.windows(2).all(|pair| pair[1] > pair[0]),
        "two lanes write one ledger, and its seq only ever climbs: {seqs:?}"
    );

    for kind in ["run_started", "model_called"] {
        let count = lines.iter().filter(|line| line["kind"] == kind).count();
        assert!(count >= 2, "both runs wrote {kind}: {count} lines");
    }
    for (at, line) in lines.iter().enumerate() {
        if line["kind"] != "model_called" {
            continue;
        }
        let run = line["run"].as_str().unwrap();
        let started = lines
            .iter()
            .position(|other| other["kind"] == "run_started" && other["run"] == run)
            .expect("a run that called a model said it started");
        assert!(
            started < at,
            "{run} called a model before the line that says it started"
        );
    }
    let frozen = lines
        .iter()
        .filter(|line| line["kind"] == "run_frozen")
        .count();
    assert_eq!(frozen, 2, "every run the desk started has to freeze");
}

#[test]
fn tp2_more_than_four_runs_start_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let rooms = ["lab/a", "lab/b", "lab/c", "lab/d", "lab/e", "lab/f"];
    for room in rooms {
        std::fs::create_dir_all(dir.path().join(room)).unwrap();
    }
    lay_rules(dir.path(), "lab", &ordinary_rules(""));
    std::fs::write(
        dir.path().join("lab").join(city::ROADMAP_FILE),
        PLAN_TWO_FREE_ROWS,
    )
    .unwrap();
    let (base_url, provider) = fake_openai(
        &["m-local"],
        rooms.iter().map(|_| completion("done", None)).collect(),
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    for room in rooms {
        worker
            .dispatch_into_lane(
                asked(room),
                "fire the kiln".to_owned(),
                "the kiln is fired".to_owned(),
                Owing::asked(wire::Reply::nowhere()),
            )
            .unwrap();
    }
    assert_eq!(
        worker.flight.in_flight(),
        u32::try_from(rooms.len()).unwrap(),
        "every prepared run drives at once"
    );
    worker.land_the_rest().unwrap();
    drop(provider);
    let frozen = history(&report.ledger_dir)
        .iter()
        .filter(|line| line["kind"] == "run_frozen")
        .count();
    assert_eq!(frozen, rooms.len(), "every run that started froze");
}
