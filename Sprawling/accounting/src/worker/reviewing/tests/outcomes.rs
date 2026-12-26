// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::landing::{OfferEnding, offered, offered_then};
use crate::worker::fixture::*;
use crate::worker::*;

fn records(report: &InitReport) -> Vec<EventRecord> {
    runtime::replay::verify_ledger_dir(&report.ledger_dir)
        .unwrap()
        .raw_lines()
        .iter()
        .map(|line| EventRecord::parse_line(line).unwrap())
        .collect()
}

fn last(lines: &[EventRecord], kind: EventKind) -> &EventRecord {
    lines.iter().rfind(|line| line.kind() == kind).unwrap()
}

fn review(addr: &str) -> wire::Command {
    wire::Command::Dispatch {
        addr: Address::parse(addr).unwrap(),
        task: "review these notes".to_owned(),
        goal: "record one decision".to_owned(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"review"),
        session: None,
        resume: None,
        images: Vec::new(),
        effort: None,
        model: None,
    }
}

fn vote(branch: &str, passed: bool) -> String {
    tool_completion(
        "checking",
        "tu_review",
        "pr",
        serde_json::json!({
            "action": "check", "project":"lab", "branch": branch, "passed": passed
        }),
    )
}

#[test]
fn a_cancelled_run_cannot_approve_a_candidate() {
    cancelled_vote(true, Stop::ProviderFailure);
}

#[test]
fn a_cancelled_run_cannot_reject_a_candidate() {
    cancelled_vote(false, Stop::ProviderFailure);
}

#[test]
fn stopping_after_the_vote_keeps_the_offer_pending() {
    cancelled_vote(true, Stop::User);
}

enum Stop {
    ProviderFailure,
    User,
}

fn cancelled_vote(passed: bool, stop: Stop) {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let dir = tempfile::tempdir().unwrap();
    let (report, branch, commit) = offered(&dir);
    let submitted = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&submitted);
    let final_reply = match stop {
        Stop::ProviderFailure => {
            Reply::refused(401, &serde_json::json!({"code":"invalid_api_key"}))
        }
        Stop::User => Reply::answered(completion("checked", None)),
    };
    let (base_url, _provider) = fake_openai_keyed(
        &["m-local"],
        vec![(
            "review these notes",
            vec![Reply::answered(vote(&branch, passed)), final_reply],
        )],
        Arc::new(move |body| {
            if body.contains("reviewed_commit") && body.contains(&commit) {
                observed.store(true, Ordering::SeqCst);
            }
        }),
    );
    let mut checker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    let before = checker.collaborating.requests.clone();
    if matches!(stop, Stop::User) {
        let cancelling = Arc::clone(&submitted);
        checker.serve(only_interrupts(Arc::new(move |_| {
            if cancelling.load(Ordering::SeqCst) {
                Interrupt::Cancel
            } else {
                Interrupt::None
            }
        })));
    }
    checker.handle(review("lab/room2")).unwrap();
    assert!(submitted.load(Ordering::SeqCst));
    let lines = records(&report);
    let frozen = last(&lines, EventKind::RunFrozen);
    let ending = frozen
        .data()
        .read::<kernel::event::record::RunFrozen>()
        .unwrap();
    assert_eq!(ending.completion, "cancelled");
    assert_eq!(
        ending.failure.is_some(),
        matches!(stop, Stop::ProviderFailure)
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.seq() > frozen.seq() && line.kind() == EventKind::CheckpointCommitted)
    );
    assert!(
        !lines
            .iter()
            .any(|line| matches!(line.kind(), EventKind::PrMerged | EventKind::PrRejected))
    );
    assert_eq!(checker.collaborating.requests, before);
    assert_eq!(
        std::fs::read_to_string(dir.path().join("lab/room1/notes.md")).unwrap(),
        "before\n"
    );
    drop(checker);
    let rebuilt = crate::worker::folds::Standing::fold(&report.ledger_dir).unwrap();
    assert_eq!(rebuilt.collaboration.requests, before);
}

#[test]
fn an_acknowledged_offer_survives_a_later_drive_error() {
    let dir = tempfile::tempdir().unwrap();
    let (report, branch, commit) = offered_then(&dir, OfferEnding::Malformed);
    let lines = records(&report);
    assert!(lines.iter().any(|line| line.kind() == EventKind::ToolResult
        && line.data().as_map()["result"]["waiting_for"].is_string()));
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.kind() == EventKind::PrOpened)
            .count(),
        1
    );
    let rebuilt = crate::worker::folds::Standing::fold(&report.ledger_dir).unwrap();
    assert_eq!(rebuilt.collaboration.requests.len(), 1);
    assert_eq!(rebuilt.collaboration.requests[0].branch, branch);
    assert_eq!(rebuilt.collaboration.requests[0].commit, commit);

    let (base_url, _provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "listing",
                "list-offers",
                "pr",
                serde_json::json!({"action":"list"}),
            ),
            vote(&branch, true),
            completion("checked", None),
        ],
    );
    let mut checker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    checker.handle(review("lab/room2")).unwrap();
    let reopened = records(&report);
    let list = reopened
        .iter()
        .find(|line| {
            line.kind() == EventKind::ToolResult
                && line.data().as_map()["tool_use_id"] == "list-offers"
        })
        .unwrap();
    let offered = &list.data().as_map()["result"]["requests"][0];
    assert_eq!(offered["project"], "lab");
    assert_eq!(offered["branch"], branch);
    assert_eq!(offered["commit"], commit);
    let decision = last(&reopened, EventKind::PrMerged);
    assert_eq!(decision.data().as_map()["reviewed_commit"], commit);
    assert_eq!(
        std::fs::read_to_string(dir.path().join("lab/room1/notes.md")).unwrap(),
        "after\n"
    );
}

#[test]
fn a_merge_belongs_to_the_project_even_when_the_review_was_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    let (report, branch, _) = offered(&dir);
    std::fs::create_dir_all(dir.path().join("garden/checker")).unwrap();
    lay_rules(dir.path(), "garden", &ordinary_rules("review = true\n"));
    let (base_url, _provider) = fake_openai(
        &["m-local"],
        vec![vote(&branch, true), completion("checked", None)],
    );
    let mut checker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    checker.handle(review("garden/checker")).unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.path().join("lab/room1/notes.md")).unwrap(),
        "after\n"
    );
    let lines = records(&report);
    let merged = last(&lines, EventKind::PrMerged);
    let receipt = merged.data().read::<collab::MergedRequest>().unwrap();
    assert_eq!(receipt.project.as_str(), "lab");
    let oid = kernel::GitOid::parse(&receipt.commit).unwrap();
    let views = crate::views::Views::rebuild(&report.ledger_dir).unwrap();
    let restored = crate::views::Views::decode(dir.path(), &views.encode().unwrap()).unwrap();
    for current in [&views, &restored] {
        for (project, expected) in [("lab", true), ("garden", false)] {
            let building = Address::parse(project).unwrap();
            let wire::Answer::Commits(page) = current
                .prepare(&wire::Query::Commits {
                    building: Some(building.clone()),
                    before: None,
                    limit: 20,
                })
                .finish()
            else {
                panic!("a page of project commits")
            };
            let listed = page.commits.iter().find(|commit| commit.oid == oid);
            assert_eq!(listed.is_some(), expected, "project {project}");
            let wire::Answer::GitStatus(status) = current
                .prepare(&wire::Query::GitStatus { building })
                .finish()
            else {
                panic!("the project is available")
            };
            assert_eq!(
                status.checkpoint.is_some_and(|commit| commit.oid == oid),
                expected
            );
            if let Some(commit) = listed {
                assert_eq!(commit.actor.as_str(), "garden/checker");
                assert_eq!(commit.run, merged.run());
                assert!(commit.message.is_some());
                assert!(commit.parents.is_some());
                assert_eq!(
                    current.prepare(&wire::Query::Commit { oid }).finish(),
                    wire::Answer::Commit(Box::new(commit.clone()))
                );
            }
        }
    }
}

#[test]
fn a_short_final_answer_neither_casts_nor_erases_an_explicit_vote() {
    use kernel::AdmissionRequirement::{Standing, Tested};
    for (content, stop, voted, admit, expected) in [
        ("", "stop", true, Standing, Some(EventKind::PrMerged)),
        (
            "unfinished",
            "length",
            true,
            Tested,
            Some(EventKind::PrRejected),
        ),
        ("", "stop", false, Standing, None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (report, branch, _) = offered(&dir);
        let mut reply: serde_json::Value =
            serde_json::from_str(&completion(content, None)).unwrap();
        reply["choices"][0]["finish_reason"] = serde_json::json!(stop);
        let mut replies = Vec::new();
        if voted {
            replies.push(vote(&branch, true));
        }
        replies.push(reply.to_string());
        let (base_url, _provider) = fake_openai(&["m-local"], replies);
        let mut checker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
        let mut check = review("lab/room2");
        let wire::Command::Dispatch { ref mut policy, .. } = check else {
            panic!("dispatch")
        };
        policy.admit = admit;
        checker.handle(check).unwrap();
        let lines = records(&report);
        let frozen = last(&lines, EventKind::RunFrozen);
        let ending = frozen
            .data()
            .read::<kernel::event::record::RunFrozen>()
            .unwrap();
        assert_eq!(ending.completion, "limit");
        assert!(ending.failure.is_none());
        let decisions = lines
            .iter()
            .map(EventRecord::kind)
            .filter(|kind| matches!(kind, EventKind::PrMerged | EventKind::PrRejected))
            .collect::<Vec<_>>();
        assert_eq!(decisions, expected.into_iter().collect::<Vec<_>>());
        assert_eq!(checker.collaborating.requests.is_empty(), voted);
    }
}

#[test]
fn cancellation_never_invents_an_offer_or_integrates_private_work() {
    let denied = || Reply::refused(401, &serde_json::json!({"code":"invalid_api_key"}));
    for (rules, final_reply, error) in [
        (
            "",
            Reply::answered("{}".to_owned()),
            Some(kernel::AxCode::WireMismatch),
        ),
        ("", denied(), None),
        ("review = true\n", denied(), None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let report = crate::worker::fixture::init_city(dir.path()).unwrap();
        std::fs::create_dir_all(dir.path().join("lab/room1")).unwrap();
        lay_rules(dir.path(), "lab", &ordinary_rules(rules));
        let (base_url, provider) = fake_openai_keyed(
            &["m-local"],
            vec![(
                "review these notes",
                vec![
                    Reply::answered(completion(
                        "in progress",
                        Some(("edit-partial", "lab/room1/partial.md")),
                    )),
                    final_reply,
                ],
            )],
            std::sync::Arc::new(|_| {}),
        );
        let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
        let result = worker.handle(review("lab/room1"));
        match error {
            Some(code) => assert_eq!(result.unwrap_err().code(), &code),
            None => {
                result.unwrap();
            }
        }
        assert!(
            provider
                .bodies()
                .iter()
                .any(|body| body.contains("edit-partial"))
        );
        let lines = records(&report);
        let frozen = last(&lines, EventKind::RunFrozen);
        assert_eq!(frozen.data().as_map()["completion"], "cancelled");
        assert!(!dir.path().join("lab/room1/partial.md").exists());
        assert!(!lines.iter().any(|line| line.kind() == EventKind::PrOpened));
        assert!(worker.collaborating.requests.is_empty());
        let checkpoint = last(&lines, EventKind::CheckpointCommitted);
        assert!(checkpoint.seq() > frozen.seq());
        let oid = checkpoint.data().as_map()["oid"].as_str().unwrap();
        drop(worker);
        let _reopened = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
        let project =
            storage::ProjectRepository::at(dir.path(), &Address::parse("lab").unwrap()).unwrap();
        let private = git2::Repository::open(project.root()).unwrap();
        let saved = private
            .find_reference(&format!("refs/sprawling/runs/{}/{oid}", frozen.run()))
            .unwrap()
            .peel_to_commit()
            .unwrap();
        assert_eq!(saved.id().to_string(), oid);
        let file = std::path::Path::new("lab/room1/partial.md");
        assert!(
            private
                .head()
                .unwrap()
                .peel_to_tree()
                .unwrap()
                .get_path(file)
                .is_err()
        );
        let entry = saved.tree().unwrap().get_path(file).unwrap();
        assert_eq!(private.find_blob(entry.id()).unwrap().content(), b"noted\n");
    }
}

#[test]
fn an_outside_review_never_receives_or_decides_a_closed_project() {
    for rules in [shut_rules("review = true\n"), "confidential = 8".to_owned()] {
        let dir = tempfile::tempdir().unwrap();
        let (_, branch, commit) = offered(&dir);
        std::fs::create_dir_all(dir.path().join("garden/checker")).unwrap();
        lay_rules(dir.path(), "garden", &ordinary_rules(""));
        lay_rules(dir.path(), "lab", &rules);
        let (base, provider) = fake_openai(
            &["m-local"],
            vec![
                tool_completion(
                    "listing",
                    "tu_list",
                    "pr",
                    serde_json::json!({"action":"list"}),
                ),
                vote(&branch, false),
                completion("done", None),
            ],
        );
        let mut checker = worker_with_provider(dir.path(), &base, "m-local").unwrap();
        let pending = checker.collaborating.requests.clone();
        checker.handle(review("garden/checker")).unwrap();
        let chats = provider.bodies();
        assert!(
            chats
                .iter()
                .filter(|b| b.contains("review these notes"))
                .count()
                >= 3
        );
        assert!(!chats.iter().any(|body| body.contains(&commit)));
        assert_eq!(checker.collaborating.requests, pending);
    }
}

#[test]
fn an_outside_review_loses_authority_if_the_project_closes_before_settlement() {
    let dir = tempfile::tempdir().unwrap();
    let (_, branch, commit) = offered(&dir);
    std::fs::create_dir_all(dir.path().join("garden/checker")).unwrap();
    lay_rules(dir.path(), "garden", &ordinary_rules(""));
    let root = dir.path().to_path_buf();
    let (base, provider) = fake_openai_keyed(
        &["m-local"],
        vec![(
            "review these notes",
            vec![
                Reply::answered(vote(&branch, true)),
                Reply::answered(completion("done", None)),
            ],
        )],
        std::sync::Arc::new(move |body| {
            if body.contains("reviewed_commit") && body.contains(&commit) {
                lay_rules(&root, "lab", &shut_rules("review = true\n"));
            }
        }),
    );
    let mut checker = worker_with_provider(dir.path(), &base, "m-local").unwrap();
    let pending = checker.collaborating.requests.clone();
    checker.handle(review("garden/checker")).unwrap();
    assert!(
        provider
            .bodies()
            .iter()
            .any(|body| body.contains("pending_admission"))
    );
    assert_eq!(checker.collaborating.requests, pending);
    assert_eq!(
        std::fs::read(dir.path().join("lab/room1/notes.md")).unwrap(),
        b"before\n"
    );
}
