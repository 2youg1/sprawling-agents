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

use super::super::*;
use crate::worker::fixture::*;

#[test]
fn a_signal_wakes_the_resident_it_was_sent_to_and_says_who_spoke() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    city::create_building(
        dir.path(),
        &Address::parse("market").unwrap(),
        city::BuildingTemplate::Minimal,
    )
    .unwrap();
    move_in(dir.path(), "market/ito");
    move_in(dir.path(), "market/hana");
    std::fs::create_dir_all(dir.path().join("market").join("store")).unwrap();

    let (base_url, provider) = fake_openai(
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
            tool_completion(
                "nobody is listening at the empty room, and that is fine",
                "tu_2",
                "signal",
                serde_json::json!({
                    "action": "send",
                    "to": "market/store",
                    "text": "anyone there?",
                }),
            ),
            completion("done", None),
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

    let started = runs_started(&report.ledger_dir);
    assert_eq!(
        started.len(),
        2,
        "one run the person asked for, one the signal woke: {started:?}"
    );
    assert!(
        started[1].contains("market/hana"),
        "the woken run belongs to whoever was spoken to: {}",
        started[1]
    );
    assert!(
        !started.iter().any(|line| line.contains("market/store")),
        "a room with nobody in it is a place, not somebody to wake"
    );
    let asked = provider.bodies().join("\n");
    assert!(
        asked.contains("@market/ito signalled you"),
        "the woken resident is told an agent spoke, and which address answers it"
    );
    assert!(
        !asked.contains("user: @market/ito"),
        "a resident never renders as the person"
    );
}

pub(super) fn runs_started(ledger_dir: &std::path::Path) -> Vec<String> {
    runtime::replay::verify_ledger_dir(ledger_dir)
        .unwrap()
        .raw_lines()
        .iter()
        .map(|line| String::from_utf8_lossy(line).into_owned())
        .filter(|line| line.contains("\"kind\":\"run_started\""))
        .collect()
}

pub(super) fn move_in(city: &std::path::Path, addr: &str) {
    let room = addr
        .split('/')
        .fold(city.to_path_buf(), |at, part| at.join(part));
    std::fs::create_dir_all(&room).unwrap();
    std::fs::write(
        room.join(city::URBANITE_FILE),
        "# URBANITE.md\n\nWorks here.\n",
    )
    .unwrap();
}

#[test]
fn what_comes_back_wakes_the_resident_who_asked_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let report = crate::worker::fixture::init_city(dir.path()).unwrap();
    city::create_building(
        dir.path(),
        &Address::parse("lab").unwrap(),
        city::BuildingTemplate::Minimal,
    )
    .unwrap();
    move_in(dir.path(), "lab/lead");
    let (base_url, provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "handing it down",
                "tu_1",
                "delegate",
                serde_json::json!({
                    "room": "lab/helper",
                    "task": "measure the thing",
                    "goal": "a number, then stop",
                }),
            ),
            completion("handed down", None),
            completion("measured", None),
            completion("read what came back", None),
        ],
    );
    let mut worker = worker_with_provider(dir.path(), &base_url, "m-local").unwrap();
    worker
        .handle(wire::Command::Dispatch {
            addr: Address::parse("lab/lead").unwrap(),
            task: "get it measured".to_owned(),
            goal: "the number is written down, then stop".to_owned(),
            policy: kernel::RunPolicy::of(kernel::Mode::Work),
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"dispatch"),
            session: None,
            resume: None,
            images: Vec::new(),
            effort: None,
            model: None,
        })
        .unwrap();
    let started = runs_started(&report.ledger_dir);
    assert_eq!(
        started.len(),
        3,
        "the lead, the helper, the lead again: {started:?}"
    );
    assert!(started[2].contains("lab/lead"), "{}", started[2]);
    assert!(
        provider
            .bodies()
            .join("\n")
            .contains("@lab/helper signalled you"),
        "the woken lead is told which room handed back"
    );
}
