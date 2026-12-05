// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use crate::worker::*;

#[test]
fn a_split_closes_the_claim_on_its_parent() {
    use crate::worker::fixture::*;
    let dir = city_with_plan(PLAN_TWO_FREE_ROWS);
    let (base_url, provider) = fake_openai(
        &["m-local"],
        vec![
            tool_completion(
                "taking a row",
                "tu_1",
                "plan",
                serde_json::json!({ "action": "claim", "node": "1" }),
            ),
            tool_completion(
                "cutting it up",
                "tu_2",
                "plan",
                serde_json::json!({
                    "action": "split",
                    "node": "1",
                    "parts": ["run the cable", "test the element"]
                }),
            ),
            completion("done", None),
        ],
    );
    let worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    let mut worker = attach_provider(worker, &base_url, "m-local").unwrap();
    let landed = worker.handle(dispatch(b"split and land"));
    drop(provider);
    let building = Address::parse("lab").unwrap();
    let rebuilt = Standing::fold(&kernel::layout::CityLayout::new(dir.path()).ledger())
        .unwrap()
        .collaboration
        .plan_holders
        .in_building(&building);

    assert_eq!(
        (
            landed.is_ok(),
            plan_lines(&worker),
            rebuilt,
            worker.holders_in(&building)
        ),
        (
            true,
            owned(&[("roadmap_claimed", "1"), ("roadmap_split", "1")]),
            std::collections::BTreeMap::new(),
            std::collections::BTreeMap::new()
        ),
        "the split closes node 1; nothing is handed back after it, and no fold holds it"
    );
}

fn city_with_plan(plan: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    std::fs::create_dir_all(dir.path().join("lab")).unwrap();
    std::fs::write(dir.path().join("lab").join(city::ROADMAP_FILE), plan).unwrap();
    dir
}

fn dispatch(key: &[u8]) -> wire::Command {
    wire::Command::Dispatch {
        addr: Address::parse("lab/room1").unwrap(),
        task: "work the plan".to_owned(),
        goal: "the plan's rows".to_owned(),
        policy: kernel::RunPolicy::of(kernel::Mode::Work),
        idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, key),
        session: None,
        resume: None,
        images: Vec::new(),
        effort: None,
        model: None,
    }
}

fn plan_lines(worker: &RunWorker) -> Vec<(String, String)> {
    worker
        .ledger
        .read_raw_lines()
        .unwrap()
        .iter()
        .map(|line| serde_json::from_slice::<serde_json::Value>(line).unwrap())
        .filter(|line| line["kind"].as_str().unwrap().starts_with("roadmap_"))
        .map(|line| {
            (
                line["kind"].as_str().unwrap().to_owned(),
                line["data"]["node"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn owned(lines: &[(&str, &str)]) -> Vec<(String, String)> {
    lines
        .iter()
        .map(|(kind, node)| ((*kind).to_owned(), (*node).to_owned()))
        .collect()
}
