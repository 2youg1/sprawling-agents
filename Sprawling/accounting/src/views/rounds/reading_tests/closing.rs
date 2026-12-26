// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::{asked, record, turns};
use kernel::Ledger;
use wire::{AxCode, AxError, EventDraft, EventKind, Payload, RunId, TimeMs};

fn closed_city(
    dir: &std::path::Path,
    run: RunId,
    drafts: Vec<(EventKind, serde_json::Value)>,
) -> wire::RoundsAnswer {
    let report = crate::worker::fixture::init_city(dir).unwrap();
    let mut ledger = storage::JsonlLedger::open(&report.ledger_dir, TimeMs::new(9))
        .unwrap()
        .0;
    for (offset, (kind, data)) in drafts.into_iter().enumerate() {
        ledger
            .append(EventDraft {
                run,
                t: TimeMs::new(u64::try_from(offset).unwrap().saturating_add(10)),
                who: "lab/parser".to_owned(),
                addr: Some(kernel::Address::parse("lab/parser").unwrap()),
                kind,
                data: Payload::new(data.as_object().unwrap().clone()).unwrap(),
                ig: false,
            })
            .unwrap();
    }
    drop(ledger);
    let mut views = crate::views::Views::rebuild(&report.ledger_dir).unwrap();
    let wire::Answer::Rounds(answer) = views.answer(&wire::Query::Rounds { run }) else {
        panic!("Rounds answers with rounds");
    };
    *answer
}

#[test]
fn an_old_close_names_the_carrier_that_stopped_it() {
    let failed = AxError::failure(AxCode::BudgetExhausted, "ask the provider", "main")
        .with_recovery("raise the ceiling, then retry the turn");
    let payload = serde_json::to_value(&failed).unwrap();
    let unpaired = [
        asked(1),
        record(
            2,
            EventKind::ToolResult,
            serde_json::json!({ "error": payload }),
        ),
        record(
            3,
            EventKind::RunFrozen,
            serde_json::json!({ "completion": "cancelled" }),
        ),
    ];
    assert_eq!(
        turns(&unpaired)[0].calls.len(),
        0,
        "a carrier row with no call to pair is dropped by the fold, which is \
         why the close has to say it"
    );

    let stopped_dir = tempfile::tempdir().unwrap();
    let stopped = closed_city(
        stopped_dir.path(),
        RunId::from_bytes([9u8; 16]),
        vec![
            (EventKind::ModelCalled, serde_json::json!({})),
            (EventKind::BudgetLimit, payload.clone()),
            (
                EventKind::RunFrozen,
                serde_json::json!({ "completion": "cancelled" }),
            ),
        ],
    );
    assert_eq!(
        stopped.closing.expect("the window held run_frozen").failure,
        Some(failed.clone()),
        "an old close still names the carrier that stopped it"
    );

    let finished_dir = tempfile::tempdir().unwrap();
    let finished = closed_city(
        finished_dir.path(),
        RunId::from_bytes([10u8; 16]),
        vec![
            (EventKind::ModelCalled, serde_json::json!({})),
            (EventKind::BudgetLimit, payload),
            (
                EventKind::RunFrozen,
                serde_json::json!({ "completion": "limit" }),
            ),
        ],
    );
    assert_eq!(
        finished
            .closing
            .expect("the window held run_frozen")
            .failure,
        None,
        "a run the ceiling cut did not stop against the carrier it met"
    );
}

#[test]
fn a_process_death_does_not_inherit_a_failure_from_an_earlier_turn() {
    let failure = AxError::failure(AxCode::BudgetExhausted, "ask the provider", "main")
        .with_recovery("raise the ceiling, then retry the turn");
    let dir = tempfile::tempdir().unwrap();
    let interrupted = closed_city(
        dir.path(),
        RunId::from_bytes([11u8; 16]),
        vec![
            (EventKind::ModelCalled, serde_json::json!({})),
            (
                EventKind::BudgetLimit,
                serde_json::to_value(failure).unwrap(),
            ),
            (EventKind::ModelCalled, serde_json::json!({})),
            (
                EventKind::RunFrozen,
                serde_json::to_value(kernel::event::record::RunFrozen::lost()).unwrap(),
            ),
        ],
    );
    let closing = interrupted
        .closing
        .expect("the interruption closed the run");
    assert!(closing.failure.is_none());
    assert_eq!(
        closing.cause,
        Some(kernel::event::record::FreezeCause::ProcessDied)
    );
}
