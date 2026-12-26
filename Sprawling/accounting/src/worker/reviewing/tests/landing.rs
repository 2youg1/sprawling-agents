// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::worker::fixture::*;
use crate::worker::*;

fn branch_opened(ledger_dir: &Path) -> String {
    let verified = runtime::replay::verify_ledger_dir(ledger_dir).unwrap();
    verified
        .raw_lines()
        .iter()
        .rev()
        .map(|line| EventRecord::parse_line(line).unwrap())
        .find(|record| record.kind() == EventKind::PrOpened)
        .expect("opening a request leaves a record naming the branch")
        .data()
        .read::<collab::OpenRequest>()
        .unwrap()
        .branch
}

pub(super) fn offered(dir: &tempfile::TempDir) -> (InitReport, String, String) {
    offered_then(dir, OfferEnding::Answered)
}

pub(super) enum OfferEnding {
    Answered,
    Malformed,
}

pub(super) fn offered_then(
    dir: &tempfile::TempDir,
    ending: OfferEnding,
) -> (InitReport, String, String) {
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let building = dir.path().join("lab");
    std::fs::create_dir_all(building.join("room1")).unwrap();
    std::fs::create_dir_all(building.join("room2")).unwrap();
    std::fs::write(building.join("room2/check.txt"), "fixture").unwrap();
    lay_rules(dir.path(), "lab", &ordinary_rules("review = true\n"));
    let note = building.join("room1").join("notes.md");
    std::fs::create_dir_all(note.parent().unwrap()).unwrap();
    std::fs::write(&note, b"before\n").unwrap();

    let (base_url, provider) = fake_openai(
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
            match ending {
                OfferEnding::Answered => completion("offered", None),
                OfferEnding::Malformed => "{}".to_owned(),
            },
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    let result = worker.handle(wire::Command::Dispatch {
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
    });
    match ending {
        OfferEnding::Answered => {
            result.unwrap();
        }
        OfferEnding::Malformed => {
            assert!(
                provider
                    .bodies()
                    .iter()
                    .any(|body| body.contains("waiting_for"))
            );
            assert_eq!(result.unwrap_err().code(), &kernel::AxCode::WireMismatch);
        }
    }

    assert_eq!(
        std::fs::read_to_string(&note).unwrap(),
        "before\n",
        "the implementer's work is invisible to the building until it is merged"
    );

    let branch = branch_opened(&report.ledger_dir);
    let commit = worker
        .collaborating
        .requests
        .iter()
        .find(|pr| pr.branch == branch)
        .unwrap()
        .commit
        .clone();
    (report, branch, commit)
}

#[test]
fn work_in_a_review_building_reaches_it_only_after_someone_else_checks_it() {
    let dir = tempfile::tempdir().unwrap();
    let (report, branch, _) = offered(&dir);
    let building = dir.path().join("lab");
    let note = building.join("room1/notes.md");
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

#[test]
fn test_evidence_belongs_to_the_declared_reviewed_commit() {
    for scope in [None, Some("work"), Some("other"), Some("candidate")] {
        let dir = tempfile::tempdir().unwrap();
        let (report, branch, commit) = offered(&dir);
        std::fs::write(
            dir.path().join("lab/.sprawling/CONFIG.toml"),
            "[sandbox]\narm = \"copied_tree\"\n",
        )
        .unwrap();
        let command = if cfg!(windows) {
            "cmd /C type check.txt"
        } else {
            "cat check.txt"
        };
        let mut args = serde_json::json!({ "command": command });
        if let Some(scope) = scope {
            args["check"] = match scope {
                "candidate" => commit.clone().into(),
                "other" => "b".repeat(40).into(),
                _ => scope.into(),
            };
        }
        let (base_url, _provider) = fake_openai(
            &["m-local"],
            vec![
                tool_completion("inspecting", "tu_check", "exec", args),
                tool_completion(
                    "checking",
                    "tu_vote",
                    "pr",
                    serde_json::json!({
                        "action": "check", "branch": branch, "passed": true,
                    }),
                ),
                completion("checked", None),
            ],
        );
        let mut checker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
        let mut policy = kernel::RunPolicy::of(kernel::Mode::Work);
        policy.admit = kernel::AdmissionRequirement::Tested;
        checker
            .handle(wire::Command::Dispatch {
                addr: Address::parse("lab/room2").unwrap(),
                task: "check the notes".to_owned(),
                goal: "check the offered commit".to_owned(),
                policy,
                idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"test"),
                session: None,
                resume: None,
                images: Vec::new(),
                effort: None,
                model: None,
            })
            .unwrap();
        let events = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
        let records = events
            .raw_lines()
            .iter()
            .map(|line| EventRecord::parse_line(line).unwrap())
            .collect::<Vec<_>>();
        let result = |id: &str| {
            records
                .iter()
                .find(|record| {
                    record.kind() == EventKind::ToolResult
                        && record.data().as_map()["tool_use_id"] == id
                })
                .unwrap()
        };
        assert_eq!(
            result("tu_check").data().as_map()["result"]["exit_code"],
            0,
            "the command really returned a zero status"
        );
        let decisions = records
            .iter()
            .filter(|record| matches!(record.kind(), EventKind::PrMerged | EventKind::PrRejected))
            .collect::<Vec<_>>();
        let expected = if scope == Some("candidate") {
            EventKind::PrMerged
        } else {
            EventKind::PrRejected
        };
        assert_eq!(decisions.len(), 1, "check target {scope:?}");
        assert_eq!(decisions[0].kind(), expected, "check target {scope:?}");
        assert!(checker.collaborating.requests.is_empty());
        let vote = result("tu_vote");
        assert!(vote.seq() < decisions[0].seq());
        let receipt = &vote.data().as_map()["result"];
        assert_eq!(
            receipt["merged"], false,
            "settlement later recorded {expected:?}"
        );
        assert_eq!(receipt["status"], "pending_admission");
        assert_eq!(receipt["reviewed_commit"], commit);
        assert_eq!(
            std::fs::read_to_string(dir.path().join("lab/room1/notes.md")).unwrap(),
            if scope == Some("candidate") {
                "after\n"
            } else {
                "before\n"
            }
        );
    }
}

#[test]
fn the_policy_taken_during_review_controls_admission() {
    use kernel::AdmissionRequirement::{Standing, Tested};
    use std::sync::atomic::{AtomicBool, Ordering};

    for (initial, changed, expected) in [
        (Standing, Tested, EventKind::PrRejected),
        (Tested, Standing, EventKind::PrMerged),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (report, branch, _) = offered(&dir);
        let (base_url, _provider) = fake_openai(
            &["m-local"],
            vec![
                tool_completion(
                    "checking",
                    "tu_review",
                    "pr",
                    serde_json::json!({ "action": "check", "branch": branch, "passed": true }),
                ),
                completion("checked", None),
            ],
        );
        let mut checker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
        let policy = kernel::RunPolicy {
            admit: initial,
            ..kernel::RunPolicy::of(kernel::Mode::Work)
        };
        let posted = AtomicBool::new(false);
        checker.serve(only_interrupts(std::sync::Arc::new(move |_| {
            if posted.swap(true, Ordering::SeqCst) {
                Interrupt::None
            } else {
                Interrupt::Policy {
                    policy: kernel::RunPolicy {
                        admit: changed,
                        ..policy
                    },
                }
            }
        })));
        checker
            .handle(wire::Command::Dispatch {
                addr: Address::parse("lab/room2").unwrap(),
                task: "check the notes".to_owned(),
                goal: "one check, then stop".to_owned(),
                policy,
                idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"policy"),
                session: None,
                resume: None,
                images: Vec::new(),
                effort: None,
                model: None,
            })
            .unwrap();
        let events = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
        let decisions = events
            .raw_lines()
            .iter()
            .map(|line| EventRecord::parse_line(line).unwrap().kind())
            .filter(|kind| matches!(kind, EventKind::PrMerged | EventKind::PrRejected))
            .collect::<Vec<_>>();
        assert_eq!(decisions, [expected], "{initial:?} changed to {changed:?}");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("lab/room1/notes.md")).unwrap(),
            if expected == EventKind::PrMerged {
                "after\n"
            } else {
                "before\n"
            }
        );
    }
}

#[test]
fn resolving_a_review_keeps_a_different_project_with_the_same_branch() {
    use kernel::AdmissionRequirement::{Standing, Tested};
    for (passed, admit) in [(false, Standing), (true, Standing), (true, Tested)] {
        let dir = tempfile::tempdir().unwrap();
        let (report, branch, _) = offered(&dir);
        let (base_url, _provider) = fake_openai(
            &["m-local"],
            vec![
                tool_completion(
                    "checking",
                    "tu_check",
                    "pr",
                    serde_json::json!({
                        "action":"check","project":"lab","branch":branch,"passed":passed
                    }),
                ),
                completion("checked", None),
            ],
        );
        let mut checker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
        let mut other = checker.collaborating.requests[0].clone();
        other.project = Address::parse("garden").unwrap();
        other.commit = "b".repeat(40);
        checker
            .record_for(
                RunId::CITY,
                effect::Line {
                    who: "garden/room1".to_owned(),
                    addr: Address::parse("garden/room1").unwrap(),
                    kind: EventKind::PrOpened,
                    data: other.payload().unwrap(),
                },
            )
            .unwrap();
        other.clone().file(&mut checker.collaborating.requests);
        let mut policy = kernel::RunPolicy::of(kernel::Mode::Work);
        policy.admit = admit;
        checker
            .handle(wire::Command::Dispatch {
                addr: Address::parse("lab/room2").unwrap(),
                task: "check the notes".to_owned(),
                goal: "decide only on lab".to_owned(),
                policy,
                idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"decide"),
                session: None,
                resume: None,
                images: Vec::new(),
                effort: None,
                model: None,
            })
            .unwrap();
        assert_eq!(
            checker.collaborating.requests.as_slice(),
            std::slice::from_ref(&other)
        );
        drop(checker);
        let rebuilt = crate::worker::folds::Standing::fold(&report.ledger_dir).unwrap();
        assert_eq!(rebuilt.collaboration.requests, [other]);
    }
}
