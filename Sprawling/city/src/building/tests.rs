// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn addr(raw: &str) -> Address {
    Address::parse(raw).unwrap()
}

#[test]
fn the_reserved_subtree_belongs_to_no_building() {
    let dir = tempfile::tempdir().unwrap();
    let err = Building::of(&addr(".sprawling/cas/ab")).unwrap_err();
    assert!(err.recovery().contains("reserved subtree"));

    let err = create(dir.path(), &addr(".sprawling"), BuildingTemplate::Minimal).unwrap_err();
    assert_eq!(err.code(), &AxCode::InvalidArgs);
    assert!(!dir.path().join(".sprawling").join(RULES_FILE).exists());
}

#[test]
fn a_raised_building_ignores_its_roadmap_and_tracks_its_spec() {
    let dir = tempfile::tempdir().unwrap();
    let building = create(dir.path(), &addr("lab"), BuildingTemplate::Minimal).unwrap();
    let root = building.root(dir.path());
    assert!(
        root.join(crate::spine_files::SPEC_FILE).is_file(),
        "a raised building starts with the SPEC form it is built from"
    );
    let ignored = std::fs::read_to_string(root.join(crate::gitignore::GITIGNORE_FILE)).unwrap();
    for line in [crate::spine_files::ROADMAP_FILE, "Memo.md"] {
        assert!(
            ignored.lines().any(|row| row.trim() == line),
            "{line} is one session's thinking and does not belong in history"
        );
    }
    for kept in [
        "!SPEC.md",
        "!Handoff.md",
        "!/Archive/",
        "!/.sprawling/RULES.toml",
        "!/.sprawling/CONFIG.toml",
    ] {
        assert!(
            ignored.lines().any(|row| row.trim() == kept),
            "{kept} is what the building promises and must survive an outer ignore rule"
        );
    }
    assert!(
        !ignored.lines().any(|row| row.trim() == "!.sprawling/"),
        "one negation over the whole reserved subtree would commit the ledger and the vault references with it"
    );
}

#[cfg(windows)]
#[expect(clippy::disallowed_methods, reason = "test fixture (child D4)")]
fn make_link(link: &Path, target: &Path) {
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .status()
        .unwrap();
    assert!(made.success(), "the fixture could not make a link");
}

#[cfg(unix)]
fn make_link(link: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[test]
fn importing_refuses_a_link_named_git() {
    let city = tempfile::tempdir().unwrap();
    let source = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    std::fs::write(elsewhere.path().join("HEAD"), "ref: refs/heads/main\n").unwrap();
    make_link(&source.path().join(".git"), elsewhere.path());

    let err = raise(
        city.path(),
        Raising {
            addr: &addr("lab"),
            template: BuildingTemplate::Minimal,
            rules: RulesText::Template,
            source: Some(source.path()),
        },
    )
    .unwrap_err();

    assert_eq!(err.code(), &AxCode::InvalidArgs);
    assert!(err.recovery().contains("links are not copied"), "{err}");
    assert!(
        !city.path().join("lab").exists(),
        "a refused import lays nothing at the target"
    );
}
