// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::worker::fixture::*;

#[test]
fn a_line_the_history_refused_is_a_change_the_city_never_made() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let plan = dir.path().join("lab").join(city::ROADMAP_FILE);
    std::fs::create_dir_all(dir.path().join("lab")).unwrap();
    std::fs::write(&plan, PLAN_TWO_FREE_ROWS).unwrap();

    let (base_url, provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "taking a row",
                "tu_1",
                "plan",
                serde_json::json!({ "action": "claim", "node": "1" }),
            ),
            completion("took it", None),
        ],
    );

    let mut worker = attach_provider(
        worker_over_faults(dir.path(), Some("roadmap_claimed")),
        &base_url,
        "m-local",
    )
    .unwrap();

    let outcome = worker.handle(wire::Command::Dispatch {
        addr: Address::parse("lab/room1").unwrap(),
        task: "take one row".to_owned(),
        goal: "one claim".to_owned(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"lost"),
        session: None,
        resume: None,
        images: Vec::new(),
        effort: None,
        model: None,
    });
    drop(provider);

    let after = std::fs::read_to_string(&plan).unwrap();
    assert_eq!(
        after, PLAN_TWO_FREE_ROWS,
        "the line never landed, so the plan on disk must stand exactly as it was"
    );

    assert!(outcome.is_ok(), "the run goes on past a refused claim");
}
