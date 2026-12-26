// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "test code"
)]

use std::path::Path;

use kernel::{Address, EventDraft, EventKind, EventRecord, Payload, RunId, Seq};
use serde_json::{Value, json};

use super::{Confidential, Cutoff, Reader, Request, Selection};

pub(crate) fn run(n: u8) -> RunId {
    RunId::parse(&format!("0198f6a2-7c4a-7bbb-9d1e-0000000000{n:02}")).unwrap()
}

pub(crate) fn addr(raw: &str) -> Address {
    Address::parse(raw).unwrap()
}

pub(crate) type Line = (RunId, Option<&'static str>, EventKind, Value);

pub(crate) fn lines(script: Vec<Line>) -> Vec<Vec<u8>> {
    lines_at(
        script
            .into_iter()
            .enumerate()
            .map(|(seq, line)| (u64::try_from(seq).unwrap(), line))
            .collect(),
    )
}

pub(crate) fn lines_at(script: Vec<(u64, Line)>) -> Vec<Vec<u8>> {
    let mut prev = kernel::GENESIS_PREV;
    let mut out = Vec::new();
    for (seq, (t, (run, at, kind, data))) in script.into_iter().enumerate() {
        let seq = u64::try_from(seq).unwrap();
        let draft = EventDraft {
            run,
            t: kernel::TimeMs::new(t),
            who: "tester".to_owned(),
            addr: at.map(addr),
            kind,
            data: Payload::new(data.as_object().cloned().unwrap()).unwrap(),
            ig: false,
        };
        let line = EventRecord::from_draft(draft, Seq::new(seq), prev)
            .canonical_line()
            .unwrap();
        prev = kernel::ledger::chain_hash(&line);
        out.push(line);
    }
    out
}

pub(crate) fn write(root: &Path, lines: &[Vec<u8>], tail: &[u8]) {
    let dir = kernel::layout::CityLayout::new(root).ledger();
    std::fs::create_dir_all(&dir).unwrap();
    let mut blob: Vec<u8> = lines
        .iter()
        .flat_map(|line| [line.as_slice(), b"\n"].concat())
        .collect();
    blob.extend_from_slice(tail);
    std::fs::write(dir.join("ledger-00000000000000000000.jsonl"), blob).unwrap();
}

pub(crate) fn confidential(root: &Path, building: &str) {
    let path = city::rules_path(root, &addr(building));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "confidential = true\nwrite = \"everything\"\n").unwrap();
}

pub(crate) fn city() -> (tempfile::TempDir, Vec<Vec<u8>>) {
    let dir = tempfile::tempdir().unwrap();
    let written = lines(vec![
        (RunId::CITY, None, EventKind::CityInitialized, json!({})),
        (
            RunId::CITY,
            Some("lab"),
            EventKind::BuildingCreated,
            json!({"addr": "lab", "template": "builds"}),
        ),
        (
            RunId::CITY,
            Some("vault"),
            EventKind::BuildingCreated,
            json!({"addr": "vault", "template": "builds"}),
        ),
        (run(1), Some("lab/a"), EventKind::RunStarted, json!({})),
        (
            run(1),
            Some("lab/a"),
            EventKind::ToolCalled,
            json!({"tool": "read"}),
        ),
        (run(2), Some("vault/b"), EventKind::RunStarted, json!({})),
        (
            run(2),
            Some("vault/b"),
            EventKind::ToolCalled,
            json!({"tool": "secret-plan"}),
        ),
        (
            run(1),
            Some("lab/a"),
            EventKind::ToolCalled,
            json!({"path": "vault/notes.md"}),
        ),
        (run(1), Some("lab/a"), EventKind::RunFrozen, json!({})),
    ]);
    write(dir.path(), &written, b"");
    confidential(dir.path(), "vault");
    (dir, written)
}

pub(crate) fn person() -> Request {
    Request {
        selection: Selection::everything(),
        reader: Reader::Person(Confidential::Withheld),
        cutoff: Cutoff::Latest,
    }
}

pub(crate) fn parsed(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}

pub(crate) fn seqs(list: &Value) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["seq"].as_str().unwrap().to_owned())
        .collect()
}

mod checking;
mod evidence;
mod lazy;
mod model;
mod reviews;
mod span;
mod tracing;

mod landing;

mod page;
