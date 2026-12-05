// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::AxCode;

use super::*;

fn addr(raw: &str) -> Address {
    Address::parse(raw).unwrap()
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_server_table_that_could_not_route_a_call_is_refused_at_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let room = addr("lab/room1");
    write(
        &path(dir.path(), &room, Layer::Building).unwrap(),
        "[[mcp]]\nlabel = \"Apps\"\ncommand = \"mcp-apps\"\n",
    );
    let err = load(dir.path(), &room).unwrap_err();
    assert_eq!(err.code(), &AxCode::ConfigInvalid);
    assert!(
        err.subject().contains("lab"),
        "the refusal says which file: {}",
        err.subject()
    );

    let err = ConfigLayer::parse(
        "[[mcp]]\nlabel = \"apps\"\ncommand = \"one\"\n\n\
         [[mcp]]\nlabel = \"apps\"\ncommand = \"two\"\n",
    )
    .unwrap_err();
    assert!(
        err.subject().contains("named the same"),
        "{}",
        err.subject()
    );

    let err = ConfigLayer::parse("[[mcp]]\nlabel = \"apps\"\ncommand = \"\"\n").unwrap_err();
    assert!(err.subject().contains("command"), "{}", err.subject());

    let err =
        ConfigLayer::parse("[[mcp]]\nlabel = \"apps\"\nprogram = \"mcp-apps\"\n").unwrap_err();
    assert_eq!(err.code(), &AxCode::ConfigInvalid);
    assert!(err.recovery().contains("[[mcp]]"));
}

#[test]
fn declared_environment_names_are_read_and_credential_shaped_ones_refused() {
    let layer = ConfigLayer::parse(
        "[sandbox]\nshell = false\nenv_passthrough = [\"ProgramFiles(x86)\", \"VSINSTALLDIR\"]\n",
    )
    .unwrap();
    let names: Vec<&str> = layer
        .sandbox()
        .unwrap()
        .env_passthrough
        .iter()
        .map(kernel::EnvVarName::as_str)
        .collect();
    assert_eq!(names, vec!["ProgramFiles(x86)", "VSINSTALLDIR"]);

    let err = ConfigLayer::parse("[sandbox]\nenv_passthrough = [\"AWS_SECRET_ACCESS_KEY\"]\n")
        .unwrap_err();
    assert_eq!(err.code(), &AxCode::ConfigInvalid);
    assert!(
        err.subject().contains("AWS_SECRET_ACCESS_KEY"),
        "the refusal names which one: {}",
        err.subject()
    );

    assert!(ConfigLayer::parse("").unwrap().sandbox().is_none());
}

#[test]
fn the_city_and_a_building_state_how_tools_reach_a_run_and_a_room_may_not() {
    use kernel::config::{CatalogExposure, Exposure, ExposureTable};
    let dir = tempfile::tempdir().unwrap();
    let room = addr("lab/room1");
    let building = addr("lab");
    let city_table = ExposureTable {
        tools: [("plan".to_owned(), Exposure::Core)].into(),
        namespaces: [("apps".to_owned(), Exposure::Off)].into(),
        skills: std::collections::BTreeMap::new(),
    };
    let building_table = ExposureTable {
        tools: [("exec".to_owned(), Exposure::Dormant)].into(),
        namespaces: std::collections::BTreeMap::new(),
        skills: std::collections::BTreeMap::new(),
    };
    write_city_setting(dir.path(), CitySetting::Catalog(&city_table)).unwrap();
    write_catalog(dir.path(), &building, &building_table).unwrap();
    assert_eq!(
        load(dir.path(), &room).unwrap().catalog,
        CatalogExposure {
            city: city_table.clone(),
            building: building_table,
        }
    );

    write_catalog(dir.path(), &building, &ExposureTable::default()).unwrap();
    let text = std::fs::read_to_string(path(dir.path(), &room, Layer::Building).unwrap()).unwrap();
    assert!(
        !text.contains("catalog"),
        "an empty table takes the key out: {text}"
    );
    assert_eq!(
        load(dir.path(), &room).unwrap().catalog,
        CatalogExposure {
            city: city_table,
            building: ExposureTable::default(),
        }
    );

    write(
        &path(dir.path(), &room, Layer::Resident).unwrap(),
        "[catalog.tools]
exec = \"off\"
",
    );
    let refused = load(dir.path(), &room).unwrap_err();
    assert!(
        refused.subject().contains("[catalog]"),
        "a room's table is refused where it is written: {refused:?}"
    );
    let misnamed = ExposureTable {
        tools: [("not a tool".to_owned(), Exposure::Off)].into(),
        namespaces: std::collections::BTreeMap::new(),
        skills: std::collections::BTreeMap::new(),
    };
    assert_eq!(
        *write_catalog(dir.path(), &building, &misnamed)
            .unwrap_err()
            .code(),
        AxCode::ConfigInvalid
    );
}

mod container;
