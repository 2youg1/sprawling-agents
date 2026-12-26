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
        wire::Query::Evidence { run },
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
        matches!(views.answer(&wire::Query::Evidence { run }), wire::Answer::Evidence(answer) if answer.items.is_empty())
    );
    assert!(
        matches!(views.answer(&wire::Query::RunHistory {run, before: None, limit: 1}), wire::Answer::History(page) if page.records.is_empty() && page.earlier.is_none())
    );
}

#[test]
fn a_pinned_job_does_not_count_as_a_commit_and_ambiguous_checkpoints_hide_the_base() {
    let job = format!("cas:b3-{}", "2".repeat(64));
    for mixed in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut payload = serde_json::json!({"job": job});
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
