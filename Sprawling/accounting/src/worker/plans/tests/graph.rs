// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::worker::fixture::*;

#[test]
fn three_ready_nodes_drive_three_runs_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    std::fs::create_dir_all(dir.path().join("lab")).unwrap();
    lay_rules(dir.path(), "lab", &ordinary_rules(""));
    std::fs::write(
        dir.path().join("lab").join(city::ROADMAP_FILE),
        PLAN_THREE_FREE_ROWS,
    )
    .unwrap();
    let (base_url, _provider) =
        fake_openai(&["m-local"], vec![completion("nothing left to do", None)]);
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker.serve_one(crate::worker::Posted {
        command: wire::Command::Pursue {
            addr: Address::parse("lab").unwrap(),
            step: wire::PursuitStep::Set {
                goal: "fire the kiln".to_owned(),
            },
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"pursue"),
        },
        reply: wire::Reply::nowhere(),
    });
    let in_the_air = worker.flight.in_flight();
    worker.land_the_rest().unwrap();

    assert_eq!(
        in_the_air, 3,
        "three ready nodes are three runs going at once"
    );
    let verified = runtime::replay::verify_ledger_dir(&report.ledger_dir).unwrap();
    let lines: Vec<serde_json::Value> = verified
        .raw_lines()
        .iter()
        .map(|line| serde_json::from_slice(line).unwrap())
        .collect();
    let frozen = lines
        .iter()
        .filter(|line| line["kind"] == "run_frozen")
        .count();
    assert_eq!(frozen, 3, "every run the pursuit started has to freeze");
}
