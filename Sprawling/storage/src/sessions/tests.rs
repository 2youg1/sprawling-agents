// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors
use std::collections::BTreeMap;

use kernel::layout::CityLayout;
use kernel::{EventDraft, EventKind, Payload, RunId, TimeMs};

use super::*;
use crate::JsonlLedger;

fn draft(where_at: Option<&str>, kind: EventKind) -> EventDraft {
    EventDraft {
        run: RunId::CITY,
        t: TimeMs::new(1),
        who: "city".to_owned(),
        addr: where_at.map(|raw| Address::parse(raw).unwrap()),
        kind,
        data: Payload::empty(),
        ig: false,
    }
}

fn city(root: &Path) -> PathBuf {
    CityLayout::new(root).ledger()
}

fn slice_of(root: &Path, room: &str) -> PathBuf {
    session_slice(&CityLayout::new(root), &Address::parse(room).unwrap())
}

fn slices(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let sessions = slice_of(root, "webapp/room")
        .parent()
        .unwrap()
        .to_path_buf();
    let mut out = BTreeMap::new();
    if !sessions.exists() {
        return out;
    }
    let mut stack = vec![sessions.clone()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let rel = path
                .strip_prefix(&sessions)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(rel, std::fs::read(&path).unwrap());
        }
    }
    out
}

#[test]
fn a_refused_projection_never_fails_the_ledger() {
    let tmp = tempfile::tempdir().unwrap();
    let ledger_dir = city(tmp.path());
    let slice = slice_of(tmp.path(), "webapp/room");
    let blocked = slice.parent().unwrap();
    std::fs::create_dir_all(blocked.parent().unwrap()).unwrap();
    std::fs::write(blocked, b"a file where the directory belongs").unwrap();

    let (mut ledger, _) = JsonlLedger::open(&ledger_dir, TimeMs::new(0)).unwrap();
    let written = ledger.append_all(vec![draft(Some("webapp/room"), EventKind::RunStarted)]);
    assert!(written.is_ok(), "the Ledger's contract holds anyway");

    let line = crate::read_raw_lines_at(&ledger_dir).unwrap().remove(0);
    let record = EventRecord::parse_line(&line).unwrap();
    let mut sessions = Sessions::for_ledger(&ledger_dir).unwrap();
    let refused = sessions.absorb(&record);
    assert!(
        refused.is_err(),
        "a projection that could not be written says so"
    );
    assert!(blocked.is_file(), "the blocked path is left as it was");
}

#[test]
fn a_ledger_that_handed_off_its_slices_files_nothing_itself() {
    let tmp = tempfile::tempdir().unwrap();
    let ledger_dir = city(tmp.path());
    let (mut ledger, _) = JsonlLedger::open(&ledger_dir, TimeMs::new(0)).unwrap();
    let handed = ledger.hand_off_session_slices();
    let handed_twice = ledger.hand_off_session_slices();
    ledger
        .append_all(vec![draft(
            Some("webapp/api-rewrite"),
            EventKind::RunStarted,
        )])
        .unwrap();
    let filed_by_the_writer = slices(tmp.path()).len();
    if let Some(mut slices_kept) = handed {
        for line in ledger.read_raw_lines().unwrap() {
            slices_kept
                .absorb(&EventRecord::parse_line(&line).unwrap())
                .unwrap();
        }
    }

    assert_eq!(
        (
            handed_twice.is_none(),
            filed_by_the_writer,
            slices(tmp.path()).into_keys().collect::<Vec<_>>()
        ),
        (true, 0, vec!["api-rewrite.jsonl".to_owned()])
    );
}
