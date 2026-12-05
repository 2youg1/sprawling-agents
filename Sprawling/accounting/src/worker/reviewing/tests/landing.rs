// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::worker::fixture::*;
use crate::worker::*;

fn branch_opened(ledger_dir: &Path) -> String {
    let verified = runtime::replay::verify_ledger_dir(ledger_dir).unwrap();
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
}

#[test]
fn work_in_a_review_building_reaches_it_only_after_someone_else_checks_it() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let building = dir.path().join("lab");
    std::fs::create_dir_all(building.join("room1")).unwrap();
    std::fs::create_dir_all(building.join("room2")).unwrap();
    lay_rules(dir.path(), "lab", &ordinary_rules("review = true\n"));
    let note = building.join("room1").join("notes.md");
    std::fs::create_dir_all(note.parent().unwrap()).unwrap();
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

    assert_eq!(
        std::fs::read_to_string(&note).unwrap(),
        "before\n",
        "the implementer's work is invisible to the building until it is merged"
    );

    let branch = branch_opened(&report.ledger_dir);
    let project =
        storage::ProjectRepository::at(dir.path(), &Address::parse("lab").unwrap()).unwrap();
    let private = git2::Repository::open(project.root()).unwrap();
    let baseline = private.head().unwrap().peel_to_commit().unwrap();
    std::fs::write(building.join("independent"), "other run").unwrap();
    let identity = storage::Provenance::new(
        RunId::CITY,
        Address::parse("lab").unwrap(),
        kernel::B3Hash::digest(b"city"),
        storage::ModelChoice {
            id: String::new(),
            effort: None,
        },
    );
    project
        .checkpoint()
        .unwrap()
        .land(
            &["lab".to_owned()],
            TimeMs::new(3000),
            &identity,
            "independent change",
        )
        .unwrap();
    drop(worker);
    for pass in [b"first review".as_slice(), b"renewed review".as_slice()] {
        let (base_url, _provider) = fake_openai(
            &["m-local"],
            vec![
                tool_completion(
                    "checking",
                    "tu_3",
                    "pr",
                    serde_json::json!({ "action": "check", "branch": branch, "passed": true }),
                ),
                completion("checked", None),
            ],
        );
        let mut checker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
        checker
            .handle(wire::Command::Dispatch {
                addr: Address::parse("lab/room2").unwrap(),
                task: "check the notes".to_owned(),
                goal: "one check, then stop".to_owned(),
                policy: kernel::RunPolicy::of(kernel::Mode::Work),
                idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, pass),
                session: None,
                resume: None,
                images: Vec::new(),
                effort: None,
                model: None,
            })
            .unwrap();
        if pass == b"first review" {
            assert_eq!(std::fs::read_to_string(&note).unwrap(), "before\n");
            assert_ne!(baseline.id(), private.head().unwrap().target().unwrap());
            assert_eq!(checker.collaborating.requests.len(), 1);
        }
    }
    assert_eq!(
        std::fs::read_to_string(building.join("independent")).unwrap(),
        "other run"
    );
    assert_eq!(
        std::fs::read_to_string(&note).unwrap(),
        "after\n",
        "once someone else has checked it, the building stands on the work"
    );
    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let history: String = verified
        .raw_lines()
        .iter()
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(history.contains("worktree_opened"));
    assert!(history.contains("pr_merged"));
}
