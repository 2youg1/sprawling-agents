// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::{Path, PathBuf};

use kernel::{Address, RunId, Seq};
use storage::{StoredSnapshot, WholeFold};

use super::*;
use crate::views::snapshot::start::{FoldStart, cut, snapshot_dir, start};
use crate::worker::RunWorker;

fn raise(worker: &mut RunWorker, names: std::ops::Range<u8>) {
    for n in names {
        worker
            .handle(wire::Command::CreateBuilding {
                addr: Address::parse(&format!("lab{n}")).unwrap(),
                template: wire::TemplateName::parse("minimal").unwrap(),
                rules: None,
                source: None,
                idem: kernel::IdemKey::derive(&RunId::CITY, Seq::FIRST, &[n]),
            })
            .unwrap();
    }
}

fn snapshots(city: &Path) -> PathBuf {
    snapshot_dir::<Views>(city)
}

fn cut_then_raise(city: &Path, more: std::ops::Range<u8>) -> (PathBuf, RunWorker) {
    let ledger = crate::worker::fixture::init_city(city).unwrap().ledger_dir;
    let mut worker = RunWorker::new(
        city,
        runtime::diagnostics::Diagnostics::off(),
        crate::worker::fixture::hands(),
    )
    .unwrap();
    raise(&mut worker, 0..3);
    cut(&ledger, &start::<Views>(&ledger).unwrap()).unwrap();
    let cut = storage::read_snapshot(&snapshots(city)).unwrap();
    assert!(matches!(cut, StoredSnapshot::Present(_)), "{cut:?}");
    raise(&mut worker, more);
    (ledger, worker)
}

fn from_genesis(city: &Path, ledger: &Path) -> Vec<u8> {
    std::fs::remove_dir_all(snapshots(city)).unwrap();
    let whole = start::<Views>(ledger).unwrap();
    assert_eq!(whole.from, FoldStart::Whole(WholeFold::NoSnapshot));
    whole.folded.encode().unwrap()
}

#[test]
fn a_tampered_snapshot_is_refused_and_the_whole_history_is_folded() {
    let dir = tempfile::tempdir().unwrap();
    let (ledger, _worker) = cut_then_raise(dir.path(), 3..5);
    let file = std::fs::read_dir(snapshots(dir.path()))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let mut bytes = std::fs::read(&file).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    std::fs::write(&file, bytes).unwrap();

    let refused = start::<Views>(&ledger).unwrap();

    assert!(
        matches!(refused.from, FoldStart::Whole(WholeFold::Damaged(_))),
        "{:?}",
        refused.from
    );
    assert_eq!(
        refused.folded.encode().unwrap(),
        from_genesis(dir.path(), &ledger)
    );
}
