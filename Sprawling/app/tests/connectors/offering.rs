// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::{Arc, Mutex};

use super::*;

#[test]
fn a_run_is_offered_the_tools_the_worker_was_handed() {
    let offered = Arc::new(Mutex::new(Vec::new()));
    let dispatched = dispatch_one_run(
        Box::new(Listeners(Arc::clone(&offered))),
        Box::new(Scripted(LISTING.to_owned())),
    );

    assert!(
        offered
            .lock()
            .unwrap()
            .iter()
            .any(|name| *name == format!("{NAMESPACE} (1)")),
        "the model was never offered {OFFERED} under {NAMESPACE}: offered {:?}; the dispatch \
         answered {dispatched}",
        offered.lock().unwrap()
    );
}

pub(crate) fn apps_rows(city_root: &std::path::Path) -> Vec<wire::CatalogTool> {
    let answer = accounting::views::ask(
        city_root,
        &wire::Query::Catalog {
            building: Address::parse(LAB).unwrap(),
        },
    )
    .unwrap();
    let wire::Answer::Catalog(catalog) = answer else {
        panic!("the capabilities question answered {answer:?}");
    };
    catalog
        .tools
        .into_iter()
        .filter(|tool| tool.namespace == NAMESPACE)
        .collect()
}

#[test]
fn a_namespace_a_building_turns_off_leaves_the_next_run_and_stays_listed() {
    use kernel::config::{Exposure, ExposureFrom, ExposureTable};
    let offered = Arc::new(Mutex::new(Vec::new()));
    let (dir, mut worker) = lab_city(
        Box::new(Listeners(Arc::clone(&offered))),
        Box::new(Scripted(two_hundred_tools())),
    );
    let first = dispatch(&mut worker, "s1");
    let rows = apps_rows(dir.path());
    assert_eq!(rows.len(), 200, "the first dispatch answered {first}");
    assert!(
        rows.iter()
            .all(|row| row.exposure == Exposure::Dormant && row.from == ExposureFrom::Default),
        "{rows:?}"
    );
    assert!(
        offered
            .lock()
            .unwrap()
            .contains(&format!("{NAMESPACE} (200)")),
        "{:?}",
        offered.lock().unwrap()
    );

    offered.lock().unwrap().clear();
    worker
        .handle(wire::Command::ConfigureBuilding(wire::BuildingSettings {
            addr: Address::parse(LAB).unwrap(),
            sandbox: None,
            mcp: None,
            desktop: None,
            context_second_threshold: None,
            catalog: Some(ExposureTable {
                tools: std::collections::BTreeMap::new(),
                namespaces: [(NAMESPACE.to_owned(), Exposure::Off)].into(),
                skills: std::collections::BTreeMap::new(),
            }),
            mcp_references: None,
            skill_pins: None,
            reading_room: None,
            idem: idem(b"catalog"),
        }))
        .unwrap();
    let second = dispatch(&mut worker, "s2");

    let named: Vec<String> = offered.lock().unwrap().clone();
    assert!(
        !named.is_empty() && !named.iter().any(|name| name.starts_with(NAMESPACE)),
        "the next run was offered {named:?}; the second dispatch answered {second}"
    );
    let rows = apps_rows(dir.path());
    assert_eq!(rows.len(), 200);
    assert!(
        rows.iter()
            .all(|row| row.exposure == Exposure::Off && row.from == ExposureFrom::Building),
        "{rows:?}"
    );
}
