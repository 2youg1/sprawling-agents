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

use kernel::B3Hash;

use crate::worker::*;

const CITY: &str = "City.md";

fn at(spelled: &str) -> Address {
    Address::parse(spelled).unwrap()
}

fn key(name: &[u8]) -> kernel::IdemKey {
    kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, name)
}

fn city() -> (tempfile::TempDir, RunWorker) {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    worker
        .handle(wire::Command::CreateBuilding {
            addr: at("lab"),
            template: wire::TemplateName::parse("minimal").unwrap(),
            rules: None,
            source: None,
            idem: key(b"lab"),
        })
        .unwrap();
    std::fs::write(dir.path().join(CITY), "the city's words\n").unwrap();
    (dir, worker)
}

#[test]
fn an_accepted_card_cannot_break_the_mayors_names() {
    let (dir, mut worker) = city();
    let mayor = dir.path().join(".sprawling/MAYOR.md");
    let before = std::fs::read(&mayor).unwrap();
    let offered = kernel::event::record::ProposalOffered {
        doc: at(".sprawling/MAYOR.md"),
        baseline: B3Hash::digest(&before),
        start: 0,
        end: 0,
        before: String::new(),
        after: "+++\nname = [\n+++\n".to_owned(),
    };
    let run = RunId::from_bytes([3u8; 16]);
    let card = documents::Offer::of(run, &offered).unwrap().id();
    worker
        .record_for(
            run,
            crate::effect::Line {
                who: "resident".to_owned(),
                addr: at("hall/mayor"),
                kind: EventKind::ProposalOffered,
                data: Payload::of(&offered).unwrap(),
            },
        )
        .unwrap();

    let refused = worker
        .handle(wire::Command::DecideProposals(wire::ProposalDecisions {
            doc: at(".sprawling/MAYOR.md"),
            decisions: vec![wire::ProposalDecision {
                proposal: card,
                verdicts: vec![kernel::event::record::SliceVerdict {
                    slice: 0,
                    verdict: kernel::event::record::Verdict::Accept,
                }],
            }],
            idem: key(b"accept"),
        }))
        .unwrap_err();

    assert_eq!(
        (refused.code(), std::fs::read(&mayor).unwrap()),
        (&kernel::AxCode::ConfigInvalid, before),
        "{refused}"
    );
}
