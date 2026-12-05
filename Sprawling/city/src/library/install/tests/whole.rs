// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

fn whole_package(parent: &Path, name: &str) -> PathBuf {
    let dir = package(parent, name, BODY);
    std::fs::create_dir_all(dir.join("scripts/lib")).unwrap();
    std::fs::create_dir_all(dir.join("empty")).unwrap();
    std::fs::write(
        dir.join("scripts/run.sh"),
        "echo fired
",
    )
    .unwrap();
    std::fs::write(
        dir.join("scripts/lib/glaze.txt"),
        "cone 6
",
    )
    .unwrap();
    std::fs::write(
        dir.join("notes.md"),
        "loose end
",
    )
    .unwrap();
    dir
}

#[test]
fn a_link_deep_inside_a_package_is_refused_by_name() {
    let city_root = tempfile::tempdir().unwrap();
    let stage = tempfile::tempdir().unwrap();
    let elsewhere = stage.path().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let src = whole_package(stage.path(), "review");
    let deep = src.join("scripts").join("lib").join("vault");
    make_link(&deep, &elsewhere);
    assert_is_link(&deep);

    let err =
        plan_install(city_root.path(), &Slot::library("utilities").unwrap(), &src).unwrap_err();
    assert_eq!(*err.code(), AxCode::InvalidArgs);
    assert!(
        err.subject().contains("vault"),
        "the refusal names the linked item: {}",
        err.subject()
    );
}

#[test]
fn an_item_deep_inside_changed_before_the_landing_refuses_the_whole() {
    let city_root = tempfile::tempdir().unwrap();
    let stage = tempfile::tempdir().unwrap();
    let src = whole_package(stage.path(), "review");
    let slot = Slot::library("utilities").unwrap();
    let planned = plan_install(city_root.path(), &slot, &src);
    assert!(
        planned.is_ok(),
        "a whole package is planned: {:?}",
        planned.as_ref().err()
    );

    std::fs::write(
        src.join("scripts/lib/glaze.txt"),
        "cone 10
",
    )
    .unwrap();
    let (seen, _store, mut register) = counted();
    let err = planned.unwrap().apply(&mut register).unwrap_err();
    assert_eq!(*err.code(), AxCode::VersionConflict);
    assert!(
        seen.borrow().is_empty(),
        "a refused install registers nothing"
    );
    assert!(!shelved_package(city_root.path(), "utilities", "review").exists());
}

#[test]
fn a_name_held_both_as_a_document_and_as_a_package_is_refused() {
    let city_root = tempfile::tempdir().unwrap();
    let stage = tempfile::tempdir().unwrap();
    let slot = Slot::library("utilities").unwrap();
    let src = package(stage.path(), "firing", BODY);
    let (_seen, _store, mut register) = counted();
    install(city_root.path(), &slot, &src, &mut register).unwrap();
    let duplicate = shelved(city_root.path(), "utilities", "firing");
    std::fs::create_dir_all(duplicate.parent().unwrap()).unwrap();
    std::fs::write(duplicate, BODY).unwrap();

    let err = plan_install(city_root.path(), &slot, &src).err();

    assert_eq!(
        err.as_ref().map(|err| *err.code()),
        Some(AxCode::InvalidArgs),
        "two holdings under one name refuse the install: {err:?}"
    );
}

#[test]
fn a_package_past_the_size_limit_is_refused() {
    let city_root = tempfile::tempdir().unwrap();
    let stage = tempfile::tempdir().unwrap();
    let src = package(stage.path(), "kiln", BODY);
    std::fs::File::create(src.join("glaze.bin"))
        .unwrap()
        .set_len(super::super::precheck::walk::PACKAGE_BYTES_LIMIT)
        .unwrap();

    let err = plan_install(city_root.path(), &Slot::library("utilities").unwrap(), &src).err();

    assert_eq!(
        err.as_ref().map(|err| *err.code()),
        Some(AxCode::InvalidArgs),
        "a package past the limit is refused: {err:?}"
    );
}
