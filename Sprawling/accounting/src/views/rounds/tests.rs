// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use super::turns;
use wire::{EventDraft, EventKind, Outcome, Payload, RunId, TimeMs};

#[test]
fn asking_for_rounds_answers_the_fold_the_view_layer_ran() {
    let dir = tempfile::tempdir().unwrap();
    let drafts = [
        (EventKind::ModelCalled, serde_json::json!({})),
        (
            EventKind::ToolCalled,
            serde_json::json!({ "id": "a", "name": "read",
                                "args": { "path": "src/lex.rs" },
                                "subject": "src/lex.rs" }),
        ),
        (
            EventKind::ToolResult,
            serde_json::json!({ "tool_use_id": "a", "name": "read", "result": "412 lines" }),
        ),
    ];
    let (mut views, run, _) = recorded(dir.path(), drafts);
    let wire::Answer::Rounds(answer) = views.answer(&wire::Query::Rounds { run }) else {
        panic!("Rounds answers with rounds");
    };
    let records = views.ledger_ask().records_of(run);
    assert_eq!(answer.run, run);
    assert_eq!(
        answer.turns,
        turns(records.iter()),
        "the server's answer is the view layer's fold of the same records"
    );
    assert_eq!(answer.turns.len(), 1, "one model call, one round");
    assert_eq!(answer.turns[0].calls[0].outcome, Outcome::Answered);
    assert_eq!(
        answer.turns[0].calls[0].subject.as_deref(),
        Some("src/lex.rs")
    );
}

fn recorded(
    dir: &std::path::Path,
    rows: impl IntoIterator<Item = (EventKind, serde_json::Value)>,
) -> (crate::views::Views, RunId, std::path::PathBuf) {
    use kernel::Ledger;
    let report = crate::worker::fixture::init_city(dir).unwrap();
    let run = RunId::from_bytes([8; 16]);
    let mut ledger = storage::JsonlLedger::open(&report.ledger_dir, TimeMs::new(9))
        .unwrap()
        .0;
    for (kind, data) in rows {
        ledger
            .append(EventDraft {
                run,
                t: TimeMs::new(9),
                who: "lab/parser".to_owned(),
                addr: None,
                kind,
                data: Payload::new(data.as_object().unwrap().clone()).unwrap(),
                ig: false,
            })
            .unwrap();
    }
    drop(ledger);
    (
        crate::views::Views::rebuild(&report.ledger_dir).unwrap(),
        run,
        report.ledger_dir,
    )
}

fn checkpoint(byte: &str) -> (EventKind, serde_json::Value) {
    (
        EventKind::CheckpointCommitted,
        serde_json::json!({"oid": byte.repeat(20)}),
    )
}

#[test]
fn a_page_of_late_rounds_never_substitutes_its_first_visible_checkpoint_for_the_opening() {
    for extra in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut rows = Vec::new();
        if extra {
            rows.push(checkpoint("ab"));
        }
        rows.push((EventKind::ModelCalled, serde_json::json!({})));
        rows.push(checkpoint("cd"));
        for _ in 4..wire::HISTORY_MAX {
            rows.push((EventKind::ModelReturned, serde_json::json!({})));
        }
        rows.push(checkpoint("de"));
        rows.push((
            EventKind::RunFrozen,
            serde_json::json!({"completion":"done"}),
        ));
        let (mut views, run, _) = recorded(dir.path(), rows);
        let wire::Answer::Rounds(rounds) = views.answer(&wire::Query::Rounds { run }) else {
            panic!("the recent rounds are still readable");
        };
        assert!(rounds.closing.is_some());
        assert_eq!(rounds.turns[0].notes.len(), 2);
        let expected = if extra {
            None
        } else {
            kernel::GitOid::parse(&"cd".repeat(20))
        };
        assert_eq!(
            rounds.opened_at, expected,
            "older events outside the page: {extra}"
        );
    }
}

#[test]
fn a_checkpoint_before_the_first_model_call_still_opens_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let (mut views, run, _) = recorded(
        dir.path(),
        [
            checkpoint("ab"),
            (EventKind::ModelCalled, serde_json::json!({})),
            checkpoint("cd"),
        ],
    );
    let wire::Answer::Rounds(rounds) = views.answer(&wire::Query::Rounds { run }) else {
        panic!("rounds");
    };
    assert_eq!(rounds.opened_at, kernel::GitOid::parse(&"ab".repeat(20)));
    let records = views.ledger_ask().records_of(run);
    assert_eq!(rounds.turns.len(), 1);
    assert_eq!(rounds.turns[0].opened, records[1].seq());
    assert_eq!(rounds.turns[0].t, records[1].t());
    assert_eq!(
        rounds.turns[0].notes,
        vec![
            wire::Note::Checkpointed {
                oid: kernel::GitOid::parse(&"ab".repeat(20)).unwrap(),
                at: records[0].seq(),
            },
            wire::Note::Checkpointed {
                oid: kernel::GitOid::parse(&"cd".repeat(20)).unwrap(),
                at: records[2].seq(),
            },
        ],
        "a reader can verify both endpoints without a synthetic turn"
    );
}

#[test]
fn only_recorded_commits_precede_the_first_real_turn() {
    let dir = tempfile::tempdir().unwrap();
    let job = format!("cas:b3-{}", "2".repeat(64));
    let (views, run, _) = recorded(
        dir.path(),
        [
            (
                EventKind::RunStarted,
                serde_json::json!({"task":"check the draft"}),
            ),
            checkpoint("ab"),
            (
                EventKind::CheckpointCommitted,
                serde_json::json!({"job": job}),
            ),
            (
                EventKind::SteerReceived,
                serde_json::json!({"source":"user", "text":"check the draft"}),
            ),
            checkpoint("cd"),
            (EventKind::ModelCalled, serde_json::json!({})),
            (EventKind::ModelCalled, serde_json::json!({})),
        ],
    );
    let whole = views.ledger_ask().records_of(run);
    let records = &whole[1..];
    assert!(turns(&records[..4]).is_empty());
    assert!(turns(records)[0].notes.is_empty());
    let folded = turns(&whole);
    assert_eq!(folded.len(), 2);
    assert_eq!(folded[0].number, 1);
    assert_eq!(folded[0].opened, records[4].seq());
    assert!(matches!(
        folded[0].notes.as_slice(),
        [wire::Note::Checkpointed { at: first, .. }, wire::Note::Checkpointed { at: second, .. }]
            if *first == records[0].seq() && *second == records[3].seq()
    ));
    assert!(folded[1].notes.is_empty());
}

#[test]
fn an_unreadable_ledger_does_not_confirm_empty_rounds_history_or_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let (mut views, run, path) = recorded(
        dir.path(),
        [
            (EventKind::ModelCalled, serde_json::json!({})),
            checkpoint("ab"),
        ],
    );
    assert!(matches!(
        views.answer(&wire::Query::Rounds { run }),
        wire::Answer::Rounds(_)
    ));
    std::fs::rename(&path, dir.path().join("held")).unwrap();
    for query in [
        wire::Query::Rounds { run },
        wire::Query::Evidence { run, before: None },
        wire::Query::RunHistory {
            run,
            before: None,
            limit: 5,
        },
    ] {
        assert!(
            matches!(views.answer(&query), wire::Answer::Unavailable { .. }),
            "{query:?}"
        );
    }
}

#[test]
fn a_real_empty_run_is_distinct_from_an_unreadable_ledger() {
    let dir = tempfile::tempdir().unwrap();
    let (mut views, run, _) = recorded(dir.path(), []);
    assert!(
        matches!(views.answer(&wire::Query::Rounds { run }), wire::Answer::Rounds(rounds) if rounds.turns.is_empty() && rounds.opened_at.is_none())
    );
    assert!(
        matches!(views.answer(&wire::Query::Evidence { run, before: None }), wire::Answer::Evidence(answer) if answer.items.is_empty())
    );
    assert!(
        matches!(views.answer(&wire::Query::RunHistory {run, before: None, limit: 1}), wire::Answer::History(page) if page.records.is_empty() && page.earlier.is_none())
    );
}

#[test]
fn a_pinned_job_does_not_count_as_a_commit_and_ambiguous_checkpoints_hide_the_base() {
    let job = format!("cas:b3-{}", "2".repeat(64));
    for (name, mixed) in [
        (job.as_str(), false),
        (job.as_str(), true),
        ("invalid", true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut payload = serde_json::json!({"job": name});
        if mixed {
            payload["oid"] = serde_json::json!("de".repeat(20));
        }
        let (mut views, run, _) = recorded(
            dir.path(),
            [
                (EventKind::ModelCalled, serde_json::json!({})),
                checkpoint("ab"),
                (EventKind::CheckpointCommitted, payload),
                checkpoint("cd"),
            ],
        );
        let wire::Answer::Rounds(rounds) = views.answer(&wire::Query::Rounds { run }) else {
            panic!("rounds");
        };
        let [first, between @ .., last] = rounds.turns[0].notes.as_slice() else {
            panic!("both commits should remain visible");
        };
        assert!(
            matches!(first, wire::Note::Checkpointed { oid, .. } if oid.to_string() == "ab".repeat(20))
        );
        assert!(
            matches!(last, wire::Note::Checkpointed { oid, .. } if oid.to_string() == "cd".repeat(20))
        );
        if mixed {
            assert!(matches!(between, [wire::Note::Unreadable { .. }]));
        } else {
            assert!(between.is_empty());
        }
        assert_eq!(
            rounds.opened_at,
            if mixed {
                None
            } else {
                kernel::GitOid::parse(&"ab".repeat(20))
            }
        );
    }
}

#[test]
fn an_orphaned_checkpoint_in_a_tail_page_stays_out_of_the_next_turn() {
    for truncated in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut rows = Vec::new();
        if truncated {
            rows.push((EventKind::ModelCalled, serde_json::json!({})));
        }
        rows.push(checkpoint("ab"));
        rows.push((EventKind::ModelCalled, serde_json::json!({})));
        rows.push(checkpoint("cd"));
        for _ in 3..wire::HISTORY_MAX {
            rows.push((EventKind::ModelReturned, serde_json::json!({})));
        }
        let (mut views, run, _) = recorded(dir.path(), rows);
        let wire::Answer::Rounds(rounds) = views.answer(&wire::Query::Rounds { run }) else {
            panic!("the last turn remains readable");
        };
        assert_eq!(rounds.turns.len(), 1);
        let turn = &rounds.turns[0];
        assert_eq!(turn.notes.len(), if truncated { 1 } else { 2 });
        assert!(matches!(
            turn.notes.last(),
            Some(wire::Note::Checkpointed { at, oid }) if *at > turn.opened && *oid == kernel::GitOid::parse(&"cd".repeat(20)).unwrap()
        ));
        assert_eq!(rounds.opened_at.is_none(), truncated);
    }
}

#[test]
fn an_unreadable_approval_page_blocks_only_runs_that_need_it_and_can_be_retried() {
    use kernel::Ledger;
    let dir = tempfile::tempdir().unwrap();
    let item = kernel::ApprovalItem {
        id: kernel::ApprovalId::new("ask-1").unwrap(),
        actor: "lab/parser".to_owned(),
        action_desc: "publish".to_owned(),
        artifact: kernel::Locator::parse(&format!("cas:b3-{}", "ab".repeat(32))).unwrap(),
        cluster_key: kernel::ClusterKey {
            class: kernel::ApprovalClass::Question,
            detail: "release".to_owned(),
        },
        created: TimeMs::new(9),
        tainted: false,
    };
    let (_, run, dir) = recorded(
        dir.path(),
        [
            (EventKind::ModelCalled, serde_json::json!({})),
            (
                EventKind::ApprovalRequested,
                serde_json::to_value(&item).unwrap(),
            ),
        ],
    );
    let mut ledger = storage::JsonlLedger::open(&dir, TimeMs::new(10)).unwrap().0;
    let other = RunId::from_bytes([9; 16]);
    let pending = kernel::ApprovalItem {
        id: kernel::ApprovalId::new("ask-2").unwrap(),
        ..item.clone()
    };
    for (run, kind, data) in [
        (
            RunId::from_bytes([10; 16]),
            EventKind::ApprovalRequested,
            Payload::of(&pending).unwrap(),
        ),
        (
            other,
            EventKind::ModelCalled,
            Payload::new(serde_json::Map::new()).unwrap(),
        ),
        (
            RunId::CITY,
            EventKind::ApprovalResolved,
            Payload::of(&kernel::event::record::ApprovalResolved {
                id: item.id,
                verdict: kernel::Ruling::Allow,
                cluster: item.cluster_key,
            })
            .unwrap(),
        ),
    ] {
        ledger
            .append(EventDraft {
                run,
                kind,
                data,
                addr: None,
                t: TimeMs::new(10),
                who: "lab/parser".to_owned(),
                ig: false,
            })
            .unwrap();
    }
    drop(ledger);
    let mut views = crate::views::Views::rebuild(&dir).unwrap();
    let read = wire::Query::Rounds { run };
    let paired = views.answer(&read);
    assert!(matches!(&paired, wire::Answer::Rounds(rounds) if matches!(
        rounds.turns[0].notes.as_slice(),
        [wire::Note::Waiting { answered: Some(at), .. }] if *at == TimeMs::new(10)
    )));
    let file = dir.join("ledger-00000000000000000000.jsonl");
    let intact = std::fs::read(&file).unwrap();
    let mut broken = intact.clone();
    broken
        .rsplit_mut(|byte| *byte == b'\n')
        .find(|line| !line.is_empty())
        .unwrap()[0] = b'!';
    std::fs::write(&file, broken).unwrap();
    assert!(matches!(
        views.answer(&read),
        wire::Answer::Unavailable { .. }
    ));
    assert!(matches!(
        views.answer(&wire::Query::RunHistory { run, before: None, limit: 5 }),
        wire::Answer::History(page) if page.records.len() == 2
    ));
    assert!(matches!(
        views.answer(&wire::Query::Rounds { run: other }),
        wire::Answer::Rounds(rounds) if rounds.turns.len() == 1
    ));
    assert!(matches!(
        views.answer(&wire::Query::ApprovalQueue),
        wire::Answer::Approvals(answer) if answer.items == [pending]
    ));
    std::fs::write(&file, intact).unwrap();
    assert_eq!(views.answer(&read), paired);
}

#[test]
fn evidence_pages_can_cross_an_empty_tail() -> Result<(), Box<dyn std::error::Error>> {
    use kernel::{B3Hash, Ledger, Locator};
    use serde_json::json;

    let dir = tempfile::tempdir()?;
    let report = crate::worker::fixture::init_city(dir.path())?;
    let run = RunId::from_bytes([84; 16]);
    let image = Locator::cas(B3Hash::digest(b"kept screenshot"));
    let mut ledger = storage::JsonlLedger::open(&report.ledger_dir, TimeMs::new(1))?.0;
    let mut add = |id, value| {
        ledger.append(EventDraft {
            run: id,
            t: TimeMs::new(10),
            who: "city".to_owned(),
            addr: None,
            kind: EventKind::ToolResult,
            data: value,
            ig: false,
        })
    };
    let screenshot = Payload::of(&json!({"result": {"image":image}}))?;
    let empty = Payload::of(&json!({"result": {}}))?;
    let found = add(run, screenshot.clone())?.seq();
    add(RunId::from_bytes([85; 16]), screenshot)?;
    let first = add(run, empty.clone())?.seq();
    for _ in 1..wire::HISTORY_MAX {
        add(run, empty.clone())?;
    }
    drop(ledger);
    let mut views = crate::views::Views::rebuild(&report.ledger_dir)?;
    let page = serde_json::from_value(json!({"evidence":{"run":run}}))?;
    let answer = serde_json::to_value(views.answer(&page))?;
    let latest = answer.get("evidence").ok_or("evidence answer")?;
    assert_eq!(latest.get("items"), Some(&json!([])));
    assert_eq!(latest.get("earlier"), Some(&json!(first)));
    let older = serde_json::from_value(json!({"evidence":{"run":run,"before":first}}))?;
    let wire::Answer::Evidence(answer) = views.answer(&older) else {
        return Err("earlier evidence answer".into());
    };
    assert_eq!(
        serde_json::to_value(&answer)?.get("before"),
        Some(&json!(first))
    );
    assert_eq!(answer.items.len(), 1);
    let item = answer.items.first().ok_or("old screenshot")?;
    assert_eq!((item.at, &item.locator), (found, &image));
    assert_eq!(
        serde_json::to_value(answer)?.get("earlier"),
        Some(&json!(null))
    );
    Ok(())
}
