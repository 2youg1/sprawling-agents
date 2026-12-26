// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::worker::fixture::*;
use crate::worker::*;

#[test]
fn a_merge_the_history_refused_leaves_the_building_where_it_was() {
    review_interrupted_at("pr_merged", true);
}

#[test]
fn a_failed_review_receipt_cannot_authorize_a_merge() {
    review_interrupted_at("pending_admission", true);
}

#[test]
fn a_failed_rejection_receipt_keeps_the_request_open() {
    review_interrupted_at("reviewed_commit", false);
}

fn review_interrupted_at(marker: &'static str, passed: bool) {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let building = dir.path().join("lab");
    std::fs::create_dir_all(building.join("room1")).unwrap();
    std::fs::create_dir_all(building.join("room2")).unwrap();
    lay_rules(dir.path(), "lab", &ordinary_rules("review = true\n"));
    let note = building.join("room1").join("notes.md");
    std::fs::write(&note, b"before\n").unwrap();

    let (base_url, _provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "reading",
                "tu_0",
                "read",
                serde_json::json!({ "file_path": "lab/room1/notes.md" }),
            ),
            tool_completion(
                "editing",
                "tu_1",
                "edit",
                serde_json::json!({
                    "file_path": "lab/room1/notes.md",
                    "old_string": "before",
                    "new_string": "after",
                }),
            ),
            tool_completion(
                "offering",
                "tu_2",
                "pr",
                serde_json::json!({ "action": "open" }),
            ),
            completion("offered", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/room1").unwrap(),
            task: "fix the notes".to_owned(),
            goal: "one edit, then offer it".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"one"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();

    let branch = {
        let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
        let mut found = None;
        for line in verified.raw_lines() {
            let record = EventRecord::parse_line(line).unwrap();
            if record.kind() == EventKind::PrOpened {
                found = record
                    .data()
                    .as_map()
                    .get("branch")
                    .and_then(|v| v.as_str())
                    .map(str::to_owned);
            }
        }
        found.expect("opening a request leaves a record naming the branch")
    };

    let (base_url, _second) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "checking",
                "tu_3",
                "pr",
                serde_json::json!({ "action": "check", "branch": branch, "passed": passed }),
            ),
            completion("checked", None),
        ],
    );
    let fs = storage::FaultFs::new(storage::FaultPlan {
        cut_at_op: None,
        cut_on_write: Some(marker),
        torn_tail: storage::TornTail::None,
    });
    let opened = storage::JsonlLedger::open_faulty(
        fs,
        &kernel::layout::CityLayout::new(dir.path()).ledger(),
        crate::Clock::now(&crate::worker::fixture::WallClock).unwrap(),
    )
    .unwrap();
    let mut checker = RunWorker::over(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
        opened,
    )
    .unwrap();
    checker
        .handle(wire::Command::AttachEndpoint {
            name: wire::ProviderName::parse("house").unwrap(),
            base_url,
            dialect: kernel::DialectKind::OpenAi,
            secret: None,
            auth_header: None,
            admit: Vec::new(),
            named: Vec::new(),
            tuning: wire::EndpointTuning::default(),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"attach"),
        })
        .unwrap();
    checker
        .handle(wire::Command::SelectModel {
            endpoint: wire::ProviderName::parse("house").unwrap(),
            model: "m-local".to_owned(),
            tag: kernel::ModelTag::Main,
            context_tokens: kernel::Window::new(32_768),
            max_output_tokens: kernel::Ceiling::new(4_096),
            input: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"select"),
        })
        .unwrap();
    let outcome = checker.handle(wire::Command::Dispatch {
        addr: Address::parse("lab/room2").unwrap(),
        task: "check the notes".to_owned(),
        goal: "one check, then stop".to_owned(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"two"),
        session: None,
        resume: None,
        images: Vec::new(),
        effort: None,
        model: None,
    });

    assert_eq!(
        std::fs::read_to_string(&note).unwrap(),
        "before\n",
        "the line saying the work was merged never landed, so the building must still stand \
         on what it had"
    );
    assert!(
        checker
            .collaborating
            .requests
            .iter()
            .any(|request| request.branch == branch)
    );
    assert!(
        outcome.is_err(),
        "a review whose line the history refused must not report success"
    );
}
