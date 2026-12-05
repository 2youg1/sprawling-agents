// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

const UNVERSIONED: &str = "[model]\neffort = \"high\"\n";

fn backups(dir: &tempfile::TempDir) -> PathBuf {
    dir.path().join("backups")
}

#[test]
fn a_file_from_a_newer_build_is_refused_and_names_the_upgrade() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("RULES.toml");
    let newer = format!("format = 2\n{UNVERSIONED}");
    std::fs::write(&path, &newer).unwrap();

    let refused = bring_forward(&path, FormatFile::Rules, &backups(&dir)).unwrap_err();
    assert_eq!(refused.code(), &AxCode::ConfigInvalid);
    assert!(refused.subject().contains("newer sprawling"), "{refused}");
    assert!(
        refused.recovery().contains("upgrade sprawling"),
        "{refused}"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), newer);

    let refused = admit_format(FormatFile::LayerConfig, &newer).unwrap_err();
    assert!(
        refused.recovery().contains("upgrade sprawling"),
        "{refused}"
    );
}

#[test]
fn a_format_that_is_not_a_positive_integer_is_refused() {
    for raw in [0, -1, i64::from(u32::MAX) + 1] {
        assert_eq!(
            admit_format(FormatFile::Rules, &format!("format = {raw}\n"))
                .unwrap_err()
                .code(),
            &AxCode::ConfigInvalid
        );
    }
    assert_eq!(
        FormatFile::LayerConfig
            .stated("format = \"two\"\n")
            .unwrap_err()
            .code(),
        &AxCode::ConfigInvalid
    );
    assert!(admit_format(FormatFile::Rules, UNVERSIONED).is_ok());
    assert!(
        admit_format(FormatFile::Rules, "nothing declared\n").is_ok(),
        "text that is not TOML is the reader's to refuse, in its own words"
    );
    assert!(admit_format(FormatFile::Rules, "format = 1\n").is_ok());
}

fn to_two(text: &str) -> Result<String, AxError> {
    Ok(format!("{FORMAT_KEY} = 2\n{text}"))
}

#[test]
fn a_city_brings_each_file_forward_and_a_refused_one_holds_none_back() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("city");
    let lab = kernel::Address::parse("lab").unwrap();
    crate::building::create(&root, &lab, crate::building::BuildingTemplate::Minimal).unwrap();
    let city_config = kernel::layout::CityLayout::new(&root).city_config();
    write_making_parents(&city_config, UNVERSIONED);
    let lab_config = crate::config_layers::Layer::Building
        .file(&root, &lab)
        .unwrap();
    std::fs::write(&lab_config, "format = 9\n").unwrap();
    let rules = crate::policy::rules_path(&root, &lab);
    let two = Format::FIRST.next().unwrap();
    let rungs = [FormatFile::LayerConfig, FormatFile::Rules].map(|file| Rung {
        file,
        from: Format::FIRST,
        rewrite: to_two,
    });
    let ladder = |_| Ladder {
        to: two,
        rungs: &rungs,
    };

    let answered: Vec<(PathBuf, Option<Format>, Option<AxCode>)> =
        climb_city(&root, ladder, &backups(&dir))
            .unwrap()
            .into_iter()
            .map(|forwarding| match forwarding.outcome {
                Ok(Forwarded::Moved { to, .. }) => (forwarding.path, Some(to), None),
                Ok(other) => panic!("{other:?} needs no line"),
                Err(err) => (forwarding.path, None, Some(*err.code())),
            })
            .collect();
    assert_eq!(
        answered,
        vec![
            (city_config.clone(), Some(two), None),
            (lab_config.clone(), None, Some(AxCode::ConfigInvalid)),
            (rules.clone(), Some(two), None),
        ]
    );
    let again: Vec<PathBuf> = climb_city(&root, ladder, &backups(&dir))
        .unwrap()
        .into_iter()
        .map(|forwarding| forwarding.path)
        .collect();
    assert_eq!(
        again,
        vec![lab_config],
        "only the refused file is answered again"
    );
}

fn write_making_parents(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}
