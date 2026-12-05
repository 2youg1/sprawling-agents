// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{Address, B3Hash, RunId, Seq};

fn city_with_lab() -> (tempfile::TempDir, Address) {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let lab = Address::parse("lab").unwrap();
    city::create_building(dir.path(), &lab, city::BuildingTemplate::Minimal).unwrap();
    (dir, lab)
}

fn admit(city_root: &Path, lab: &Address, names: &[&str]) {
    let path = city::rules_path(city_root, lab);
    let base = std::fs::read_to_string(&path).unwrap();
    let mut document: toml::Table = toml::from_str(&base).unwrap();
    document.insert(
        "reading_room".to_owned(),
        toml::Value::Array(
            names
                .iter()
                .map(|name| toml::Value::String((*name).to_owned()))
                .collect(),
        ),
    );
    let body = toml::to_string_pretty(&document).unwrap();
    city::write_rules_against(city_root, lab, &base, &body).unwrap();
}

fn save_pins_result(
    city_root: &Path,
    lab: &Address,
    name: &str,
    pin: B3Hash,
) -> Result<(), kernel::AxError> {
    run_settings(
        city_root,
        wire::BuildingSettings {
            addr: lab.clone(),
            sandbox: None,
            mcp: None,
            desktop: None,
            context_second_threshold: None,
            catalog: None,
            mcp_references: None,
            skill_pins: Some(BTreeMap::from([(name.to_owned(), pin)])),
            reading_room: Some(vec![name.to_owned()]),
            idem: kernel::IdemKey::derive(
                &RunId::CITY,
                Seq::FIRST,
                format!("save-pins:{name}:{pin}").as_bytes(),
            ),
        },
    )
}

fn run_settings(city_root: &Path, settings: wire::BuildingSettings) -> Result<(), kernel::AxError> {
    let mut worker = crate::worker::RunWorker::new(
        city_root,
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    worker.handle(wire::Command::ConfigureBuilding(settings))
}

fn candidate(city_root: &Path, lab: &Address, name: &str) -> B3Hash {
    let home = crate::home::Home::detect().unwrap();
    let cas = storage::Cas::open(&kernel::layout::CityLayout::new(city_root).cas()).unwrap();
    city::Library::scan(city_root, Some(lab), home.path(), &|digest| {
        cas.get(digest).map_err(storage::StorageError::into_ax)
    })
    .unwrap()
    .all()
    .into_iter()
    .find(|holding| holding.name == name)
    .unwrap()
    .hash
}

#[test]
fn a_pin_for_a_rewritten_external_skill_is_refused_before_anything_lands() {
    let (dir, lab) = city_with_lab();
    let outside = dir.path().join("outside-skills");
    let package = outside.join("roam");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("SKILL.md"), "# Outside one\n").unwrap();
    std::fs::write(
        dir.path()
            .join(kernel::RESERVED_PREFIX)
            .join(city::CONFIG_FILE),
        format!(
            "[skills]\nshelves = [{}]\n",
            serde_json::to_string(&outside.to_string_lossy()).unwrap()
        ),
    )
    .unwrap();
    admit(dir.path(), &lab, &["roam"]);
    let stale = candidate(dir.path(), &lab, "roam");
    std::fs::write(package.join("SKILL.md"), "# Outside two\n").unwrap();

    let refused = save_pins_result(dir.path(), &lab, "roam", stale).unwrap_err();

    assert_eq!(refused.code(), &kernel::AxCode::VersionConflict);
    assert!(
        refused.recovery().contains("catalog"),
        "the recovery names where the person settles the change: {}",
        refused.recovery()
    );
    let file = kernel::layout::CityLayout::new(dir.path()).config(&lab);
    assert!(
        !file.exists(),
        "a refused save left {} behind",
        file.display()
    );
}
