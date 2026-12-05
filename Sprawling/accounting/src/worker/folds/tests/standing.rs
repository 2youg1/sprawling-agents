// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::views::governance::BlockedJob;
use crate::worker::fixture::*;
use crate::worker::*;
use kernel::Locator;

#[test]
fn what_a_worker_holds_is_what_a_restart_rebuilds() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    std::fs::create_dir_all(dir.path().join("market").join("ito")).unwrap();
    std::fs::create_dir_all(dir.path().join("market").join("hana")).unwrap();
    lay_rules(dir.path(), "market", &ordinary_rules(""));

    let (base_url, _provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "asking hana",
                "tu_1",
                "signal",
                serde_json::json!({
                    "action": "send",
                    "to": "market/hana",
                    "text": "what is your rate?",
                }),
            ),
            completion("asked", None),
            completion("nothing to add", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("market/ito").unwrap(),
            task: "ask hana what she charges".to_owned(),
            goal: "a price".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();

    let rebuilt = Standing::fold(&report.ledger_dir).unwrap().collaboration;
    let live_queues: std::collections::BTreeMap<String, u32> = worker
        .collaborating
        .rooms
        .queued()
        .into_iter()
        .map(|(room, waiting)| (room.as_str().to_owned(), waiting))
        .collect();
    let rebuilt_queues: std::collections::BTreeMap<String, u32> = rebuilt
        .inboxes
        .iter()
        .filter(|(_, queue)| queue.pending() > 0)
        .map(|(room, queue)| (room.as_str().to_owned(), queue.pending()))
        .collect();
    assert_eq!(
        live_queues, rebuilt_queues,
        "a queue the working city holds is a queue a restart finds"
    );
    assert_eq!(
        worker.collaborating.goals.len(),
        rebuilt.goals.len(),
        "the ground claimed is folded from one rule"
    );
    assert_eq!(
        worker.collaborating.requests.len(),
        rebuilt.requests.len(),
        "the register of open requests is folded from one rule"
    );

    let item = kernel::ApprovalItem {
        id: kernel::ApprovalId::new("item-held").unwrap(),
        actor: "market/ito".to_owned(),
        action_desc: "ask hana what she charges".to_owned(),
        artifact: Locator::parse("file:market/ito@0000000000000000000000000000000000000000")
            .unwrap(),
        cluster_key: kernel::ClusterKey {
            class: kernel::ApprovalClass::Question,
            detail: "market/ito".to_owned(),
        },
        created: TimeMs::new(1),
        tainted: false,
    };
    let started = {
        let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
        let mut first = None;
        for line in verified.raw_lines() {
            let record = EventRecord::parse_line(line).unwrap();
            if record.kind() == EventKind::RunStarted && first.is_none() {
                first = Some(record.run());
            }
        }
        first.expect("a dispatch starts a run")
    };
    worker
        .record_for(
            started,
            effect::Line {
                who: "market/ito".to_owned(),
                addr: Address::parse("market/ito").unwrap(),
                kind: EventKind::ApprovalRequested,
                data: Payload::new(
                    serde_json::to_value(&item)
                        .unwrap()
                        .as_object()
                        .cloned()
                        .unwrap(),
                )
                .unwrap(),
            },
        )
        .unwrap();
    let refolded = Standing::fold(&report.ledger_dir).unwrap().governance;
    assert_eq!(
        worker.governance.origins, refolded.origins,
        "what a waiting item is holding up is folded from one rule, so an answer after a \
         restart resumes the work an answer before it would have"
    );
    assert_eq!(
        worker.governance.origins.get("item-held"),
        Some(&BlockedJob {
            addr: Address::parse("market/ito").unwrap(),
            run: started,
        }),
        "and the comparison above is not two empty maps agreeing"
    );
}

#[test]
fn an_unreadable_approval_item_stops_the_fold() {
    let mut governance = Governance::empty();
    let payload = Payload::new(
        serde_json::json!({"id": "ap_1", "shape": "a shape this build does not know"})
            .as_object()
            .unwrap()
            .clone(),
    )
    .unwrap();
    let refused = governance
        .absorb(
            EventKind::ApprovalRequested,
            RunId::CITY,
            Some(&Address::parse("lab").unwrap()),
            &payload,
        )
        .unwrap_err();
    assert_eq!(refused.code(), &AxCode::WireMismatch);
    assert!(
        !refused.recovery().is_empty(),
        "a refusal a person meets on start-up says what to do next"
    );
}
