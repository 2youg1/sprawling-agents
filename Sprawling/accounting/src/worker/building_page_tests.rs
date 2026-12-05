// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn the_desktop_allowlist_is_written_where_no_resident_reaches_it() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    let lab = Address::parse("lab").unwrap();
    worker
        .handle(wire::Command::CreateBuilding {
            addr: lab.clone(),
            template: wire::TemplateName::parse("minimal").unwrap(),
            rules: None,
            source: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"create"),
        })
        .unwrap();

    let allowlist = "[[window]]\ntitle = \"kusanagi\"\n";
    worker
        .handle(wire::Command::ConfigureBuilding(wire::BuildingSettings {
            addr: lab.clone(),
            sandbox: None,
            mcp: None,
            desktop: Some(allowlist.to_owned()),
            context_second_threshold: None,
            catalog: None,
            mcp_references: None,
            skill_pins: None,
            reading_room: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"desktop"),
        }))
        .unwrap();

    let at = city::desktop_scope_path(dir.path(), &lab);
    assert_eq!(
        std::fs::read_to_string(&at).expect("the allowlist is on disk"),
        allowlist,
        "the bytes a person wrote are the bytes the connector reads"
    );
    let inside = Address::parse(&format!(
        "lab/{}/{}",
        kernel::RESERVED_PREFIX,
        city::DESKTOP_SCOPE_FILE
    ))
    .expect("the path an address spells");
    assert!(
        inside.is_reserved(),
        "it lands inside the subtree no write domain reaches"
    );
}

#[test]
fn a_rules_write_against_a_moved_file_or_that_does_not_evaluate_lands_nothing() {
    let dir = tempfile::tempdir().unwrap();
    crate::worker::fixture::init_city(dir.path()).unwrap();
    let mut worker = RunWorker::new(
        dir.path(),
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    let lab = Address::parse("lab").unwrap();
    worker
        .handle(wire::Command::CreateBuilding {
            addr: lab.clone(),
            template: wire::TemplateName::parse("minimal").unwrap(),
            rules: None,
            source: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, b"create"),
        })
        .unwrap();
    let path = city::rules_path(dir.path(), &lab);
    let read = || std::fs::read_to_string(&path).unwrap();
    let opened = read();
    let moved = format!("{opened}# a note the Mayor added\n");
    std::fs::write(&path, &moved).unwrap();
    let mut put = |base: &str, body: &str, tag: &[u8]| {
        worker
            .handle(wire::Command::PutRules(wire::RulesWrite {
                building: lab.clone(),
                base: base.to_owned(),
                body: body.to_owned(),
                idem: kernel::IdemKey::derive(&RunId::CITY, kernel::Seq::FIRST, tag),
            }))
            .map_err(|err| *err.code())
    };
    let booked = |dir: &std::path::Path| {
        let ledger = kernel::layout::CityLayout::new(dir).ledger();
        runtime::replay::verify_ledger_dir(&ledger)
            .unwrap()
            .raw_lines()
            .iter()
            .map(|line| kernel::EventRecord::parse_line(line).unwrap())
            .filter(|record| record.kind() == kernel::EventKind::RulesChanged)
            .count()
    };
    let before = booked(dir.path());

    let stale = put(
        &opened,
        &format!("{opened}# from a page left open\n"),
        b"stale",
    );
    let unread = put(&moved, "confidential = \"perhaps\"\n", b"unread");
    assert_eq!(
        (stale, unread, read(), booked(dir.path())),
        (
            Err(AxCode::VersionConflict),
            Err(AxCode::ConfigInvalid),
            moved.clone(),
            before
        )
    );

    let kept = format!("{moved}# and one from the page\n");
    put(&moved, &kept, b"kept").unwrap();
    assert_eq!(
        (read(), booked(dir.path())),
        (kept, before.saturating_add(1))
    );
}
