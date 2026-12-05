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

use std::sync::{Arc, Mutex};

use accounting::worker::genesis::{Adopt, form};
use kernel::{AxError, IdemKey, RunId, Seq};
use sprawling::assembly;

struct OneItem;

impl accounting::Machine for OneItem {
    fn report(&self, _city: &std::path::Path) -> wire::DoctorAnswer {
        wire::DoctorAnswer {
            items: vec![wire::DoctorItem {
                name: "scripted".to_owned(),
                tier: wire::DoctorTier::Use,
                need: wire::DoctorNeed::Optional,
                homepage: None,
                state: wire::DoctorState::Absent {
                    absence: wire::DoctorAbsence::NotOnSearchPath,
                },
                install: wire::DoctorInstall::Manual {
                    how: "script it".to_owned(),
                },
                pinned: None,
                pack: None,
            }],
            tiers: Vec::new(),
            sandbox: wire::DoctorSandbox {
                arm: wire::DoctorSandboxArm::CopiedTree,
                named: wire::SandboxArm::CopiedTree,
                coverage: Vec::new(),
            },
            custody: wire::DoctorCustody {
                store: wire::DoctorCustodyStore::SessionMemory,
                keeps: wire::DoctorCustodyLifetime::ThisProcess,
                refusal: None,
            },
            core: wire::DoctorCore::HeldBySetting,
            scanning: wire::DoctorScanning::DoesNotApply,
        }
    }

    fn install(&self, item: &str, _runnable: &accounting::Runnable<'_>) -> Result<(), AxError> {
        panic!("a refresh installed {item}")
    }
}

#[test]
fn a_refresh_counts_the_items_the_machine_it_was_handed_answered() {
    let dir = tempfile::tempdir().unwrap();
    form(
        dir.path(),
        Adopt::Nothing,
        assembly::hands(gateway::Custodian::in_memory()),
    )
    .unwrap();
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let heard = Arc::clone(&lines);
    let log = runtime::diagnostics::Diagnostics::new(
        runtime::diagnostics::Level::Effect,
        Box::new(move |entry| heard.lock().unwrap().push(entry.message.to_owned())),
    );
    let mut worker = accounting::worker::RunWorker::new(
        dir.path(),
        log,
        assembly::hands(gateway::Custodian::in_memory()),
    )
    .unwrap()
    .with_machine(Box::new(OneItem));

    worker
        .handle(wire::Command::DoctorRefresh {
            idem: IdemKey::derive(&RunId::CITY, Seq::FIRST, b"refresh"),
        })
        .unwrap();

    let looked: Vec<String> = lines
        .lock()
        .unwrap()
        .iter()
        .filter(|line| line.starts_with("looked at this machine again"))
        .cloned()
        .collect();
    assert_eq!(
        looked,
        vec!["looked at this machine again: 1 item(s)".to_owned()]
    );
}
