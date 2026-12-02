// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::{Path, PathBuf};

use kernel::config::SearchConfiguration;
use kernel::layout::CityLayout;
use kernel::{Address, AxCode, SessionName};

use super::{Position, check};
use crate::building::{BuildingTemplate, create};
use crate::{
    Layer, SessionShape, config_path, load_config, open_room, own_layer, rules_path, schedule_path,
    watch_path, write_session,
};

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn at(line: usize, column: usize) -> Option<Position> {
    Some(Position { line, column })
}

#[test]
fn a_city_whose_files_all_parse_has_no_findings() {
    let dir = tempfile::tempdir().unwrap();
    let lab = Address::parse("lab").unwrap();
    create(dir.path(), &lab, BuildingTemplate::Minimal).unwrap();

    let report = check(dir.path()).unwrap();

    assert_eq!(report.findings, Vec::new());
    assert!(report.read >= 1, "the building's RULES.toml was read");
}

#[test]
fn each_kind_of_file_is_refused_at_the_line_and_column_of_its_error() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let lab = Address::parse("lab").unwrap();
    create(root, &lab, BuildingTemplate::Minimal).unwrap();
    let rules = rules_path(root, &lab);
    let written = std::fs::read_to_string(&rules).unwrap();
    write(&rules, &format!("\n   stray = 1\n{written}"));
    let city_config = CityLayout::new(root).city_config();
    write(&city_config, "# the city\n  wrong = true\n");
    let lab_config = config_path(root, &lab, Layer::Building).unwrap();
    write(&lab_config, "\n\n[sandbox]\nshell = false\nwat = 1\n");
    write(&schedule_path(root), "[[job]]\nname = \"a\"\n    zap = 2\n");
    write(&watch_path(root), "\n[[source]]\nname = \"a\"\n\tzap = 1\n");

    let report = check(root).unwrap();
    let found: Vec<(PathBuf, Option<Position>, &AxCode)> = report
        .findings
        .iter()
        .map(|finding| (finding.path.clone(), finding.at, finding.error.code()))
        .collect();

    let invalid = &AxCode::ConfigInvalid;
    assert_eq!(
        found,
        vec![
            (city_config, at(2, 3), invalid),
            (lab_config, at(5, 1), invalid),
            (rules, at(2, 4), invalid),
            (schedule_path(root), at(3, 5), invalid),
            (watch_path(root), at(4, 2), invalid),
        ]
    );
    assert_eq!(report.read, 5);
}

#[test]
fn a_config_is_checked_read_and_written_at_the_layer_that_owns_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let lab = Address::parse("lab").unwrap();
    create(root, &lab, BuildingTemplate::Minimal).unwrap();
    let room = open_room(root, &lab, &SessionName::parse("room1").unwrap()).unwrap();
    let room_config = config_path(root, &room, Layer::Resident).unwrap();
    let search_off = "[search]\nchoice = \"off\"\n";
    write(&room_config, search_off);

    let report = check(root).unwrap();
    assert_eq!(report.findings.len(), 1, "{report:?}");
    let finding = report.findings.first().unwrap();
    assert_eq!(finding.path, room_config);
    assert_eq!(finding.at, None);
    assert_eq!(finding.error.code(), &AxCode::ConfigInvalid);
    assert!(finding.error.subject().contains("[search]"));
    assert!(finding.error.subject().contains("building"));
    assert!(finding.error.recovery().contains("move `[search]`"));
    let path = room_config.display().to_string();
    assert!(!finding.error.subject().contains(path.as_str()));

    let refused = load_config(root, &room).unwrap_err();
    assert_eq!(refused.code(), finding.error.code());
    assert_eq!(refused.action(), finding.error.action());
    assert_eq!(
        refused.subject(),
        format!("{path}: {}", finding.error.subject())
    );
    assert_eq!(refused.recovery(), finding.error.recovery());

    let session = SessionShape::new("m-local", None, None);
    let refused = write_session(root, &room, &session).unwrap_err();
    assert_eq!(refused.code(), finding.error.code());
    assert_eq!(std::fs::read(&room_config).unwrap(), search_off.as_bytes());

    let lab_config = config_path(root, &lab, Layer::Building).unwrap();
    std::fs::rename(&room_config, &lab_config).unwrap();
    assert!(check(root).unwrap().findings.is_empty());
    for address in [&lab, &room] {
        assert_eq!(
            load_config(root, address).unwrap().search,
            SearchConfiguration::Off
        );
    }

    write_session(root, &lab, &session).unwrap();
    let written = own_layer(root, &lab).unwrap();
    assert_eq!(written.model(), Some("m-local"));
    assert_eq!(written.search(), Some(&SearchConfiguration::Off));
}
