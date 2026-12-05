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

use crate::worker::*;
use kernel::Locator;

#[test]
fn an_answer_lands_in_the_history_and_a_delegate_cannot_answer_its_own_action() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();

    let item = kernel::ApprovalItem {
        id: kernel::ApprovalId::new("item-1").unwrap(),
        actor: "lab/room1".to_owned(),
        action_desc: "send the release mail".to_owned(),
        artifact: Locator::parse(&format!("cas:b3-{}", "ab".repeat(32))).unwrap(),
        cluster_key: kernel::ClusterKey {
            class: kernel::ApprovalClass::Question,
            detail: "mail:release".to_owned(),
        },
        created: kernel::TimeMs::new(1_000),
        tainted: false,
    };
    let payload = Payload::new(
        serde_json::to_value(&item)
            .unwrap()
            .as_object()
            .cloned()
            .unwrap(),
    )
    .unwrap();
    worker
        .record(EventKind::ApprovalRequested, payload)
        .unwrap();

    worker
        .handle(wire::Command::SetAutonomy {
            scope: wire::HaltScope::City,
            autonomy: kernel::Autonomy::Delegate(kernel::ResidentId::new("lab/room1").unwrap()),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"autonomy"),
        })
        .unwrap();
    let err = worker
        .answer_approval(
            &kernel::ApprovalId::new("item-1").unwrap(),
            kernel::Ruling::Allow,
            &kernel::Answerer::Resident(kernel::ResidentId::new("lab/room1").unwrap()),
        )
        .unwrap_err();
    assert_eq!(err.code(), &AxCode::ApprovalDenied);
    assert!(err.subject().contains("SelfApprovalBarred"));

    worker
        .handle(wire::Command::Approve {
            item: kernel::ApprovalId::new("item-1").unwrap(),
            verdict: kernel::Ruling::Allow,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"approve"),
        })
        .unwrap();

    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let history: String = verified
        .raw_lines()
        .iter()
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(history.contains("autonomy_changed"));
    assert!(history.contains("approval_resolved"));

    let err = worker
        .handle(wire::Command::Approve {
            item: kernel::ApprovalId::new("item-1").unwrap(),
            verdict: kernel::Ruling::Allow,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"approve"),
        })
        .unwrap_err();
    assert!(err.recovery().contains("not waiting"));

    drop(worker);
    let restarted = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    assert!(restarted.governance.pending.is_empty());
    assert_eq!(
        restarted.governance.autonomy,
        kernel::Autonomy::Delegate(kernel::ResidentId::new("lab/room1").unwrap())
    );
}
