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

use crate::worker::fixture::*;
use crate::worker::*;

#[test]
fn work_handed_down_becomes_a_run_that_cannot_hand_it_down_again() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let (base_url, _provider) = fake_openai(
        &["m-local"],
        vec![
            completion_with(
                "handing it down",
                "delegate",
                "tu_1",
                serde_json::json!({
                    "room": "lab/helper",
                    "task": "measure the thing",
                    "goal": "a number, then stop",
                }),
            ),
            completion("waiting on a person", None),
            completion_with(
                "handing it down",
                "delegate",
                "tu_2",
                serde_json::json!({
                    "room": "lab/helper",
                    "task": "measure the thing",
                    "goal": "a number, then stop",
                }),
            ),
            completion("done", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::CreateBuilding {
            addr: Address::parse("lab").unwrap(),
            template: wire::TemplateName::parse("minimal").unwrap(),
            rules: None,
            source: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"create"),
        })
        .unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/room1").unwrap(),
            task: "get it measured".to_owned(),
            goal: "the number is written down, then stop".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();
    assert!(
        city::job_path(dir.path(), &Address::parse("lab/helper").unwrap()).exists(),
        "the delegate was never given a job file"
    );
    assert!(
        worker.governance.pending.is_empty(),
        "a spawn is decided by the type, not by a person"
    );

    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let history: String = verified
        .raw_lines()
        .iter()
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        history.contains("lab/helper"),
        "the delegate's own run started in the room it was given"
    );
    assert!(
        city::job_path(dir.path(), &Address::parse("lab/helper").unwrap()).exists(),
        "and it was given a task file of its own"
    );
    assert!(
        history.contains("E_DELEGATION_DEPTH") || !history.contains("lab/grandchild"),
        "a delegate that delegated would have opened a third room"
    );
    assert!(
        history.contains("handback"),
        "what came back is waiting in the room that asked: {history}"
    );
    assert!(
        history.contains("lab/helper finished"),
        "the handback names the room the work was done in"
    );
    let child = Address::parse("lab/helper").unwrap();
    let parent = Address::parse("lab/room1").unwrap();
    let artifact = worker.collaborating.joins[&parent]
        .artifacts()
        .find(|artifact| artifact.node().as_str() == child.as_str())
        .unwrap();
    let kernel::Locator::Cas { hash, .. } = artifact.at() else {
        panic!("a handback must point to its pinned account")
    };
    let read = |home: &str| {
        let home = Address::parse(home).unwrap();
        let reader = runtime::BoundReader::new(
            dir.path(),
            std::sync::Arc::new(move |target| {
                kernel::address::may_read(&home, target, || Ok(true))
            }),
            &kernel::layout::CityLayout::new(dir.path()).cas(),
        );
        reader.open(&artifact.at().to_string(), "read")
    };
    let mut account = String::new();
    std::io::Read::read_to_string(&mut read("lab").unwrap(), &mut account).unwrap();
    assert!(matches!(read("outside"), Err(error) if error.code() == &kernel::AxCode::GateDenied));
    let origins = worker.cas.origins(hash).unwrap();
    assert_eq!(origins.len(), 1);
    let run = origins[0].run;
    assert_ne!(run, kernel::RunId::CITY);
    assert!(verified.lines().iter().any(|line| matches!(
        line,
        runtime::replay::VerifiedLine::Known { record, .. }
            if record.run() == run
                && record.kind() == kernel::EventKind::RunStarted
                && record.addr() == Some(&child)
    )));
    let frozen = verified
        .lines()
        .iter()
        .rev()
        .find_map(|line| {
            let runtime::replay::VerifiedLine::Known { record, .. } = line else {
                return None;
            };
            (record.kind() == kernel::EventKind::RunFrozen && record.run() == run).then_some(record)
        })
        .unwrap();
    let cites = &frozen.data().as_map()["evidence"];
    assert_eq!(cites[0]["kind"], "model_returned");
    assert_eq!(
        account,
        format!(
            "room: lab/helper\nby: {}\nending: done\nrun: {}\nevidence: {cites}\n",
            artifact.by(),
            frozen.run()
        )
    );
    assert_eq!(origins[0].building, child);
}

#[test]
fn stopped_children_pin_their_own_run_without_citing_a_result_or_joining() {
    let dir = tempfile::tempdir().unwrap();
    init_city(dir.path()).unwrap();
    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        hands(),
    )
    .unwrap();
    let parent = Address::parse("lab/parent").unwrap();
    for (tag, completion) in [
        (8, kernel::Completion::Limit),
        (9, kernel::Completion::Cancelled),
    ] {
        let child = Dispatched {
            run: kernel::RunId::from_bytes([tag; 16]),
            addr: Address::parse("lab/helper").unwrap(),
            who: "lab/helper".to_owned(),
            completion,
        };
        let arrived = worker.deliver_handback(&parent, &child).unwrap();
        let Some(collab::Handback::Stopped { claim, .. }) =
            collab::Handback::from_signal(arrived.signal()).unwrap()
        else {
            panic!("a stopped child must return a refusal")
        };
        let kernel::Locator::Cas { hash, .. } = claim.at() else {
            panic!("missing account")
        };
        let text = String::from_utf8(worker.cas.get(hash).unwrap()).unwrap();
        assert_eq!(
            text,
            format!(
                "room: lab/helper\nby: lab/helper\nending: {}\nrun: {}\n",
                child.completion.name(),
                child.run
            )
        );
        assert!(!worker.collaborating.joins.contains_key(&parent));
        worker
            .record_landing(arrived, child.run, &child.who)
            .unwrap();
    }
}
