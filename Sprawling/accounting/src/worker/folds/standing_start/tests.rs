// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use kernel::{Address, RunId, Seq};
use storage::StoredSnapshot;

use super::*;
use crate::views::snapshot::start::snapshot_dir;
use crate::worker::RunWorker;

fn raise(worker: &mut RunWorker, names: std::ops::Range<u8>) {
    for n in names {
        let create = |name: &str, key: u8| wire::Command::CreateBuilding {
            addr: Address::parse(name).unwrap(),
            template: wire::TemplateName::parse("minimal").unwrap(),
            rules: None,
            source: None,
            idem: kernel::IdemKey::derive(&RunId::CITY, Seq::FIRST, &[n, key]),
        };
        worker.handle(create(&format!("lab{n}"), 0)).unwrap();
        let repeat = worker.handle(create("lab0", 1));
        assert!(n == 0 || repeat.is_err(), "{repeat:?}");
    }
}

#[test]
fn a_worker_refuses_a_line_rewritten_before_the_snapshot_in_a_sealed_segment() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = crate::worker::fixture::init_city(dir.path())
        .unwrap()
        .ledger_dir;
    let open = || {
        RunWorker::new(
            dir.path(),
            runtime::diagnostics::Diagnostics::off(),
            crate::worker::fixture::hands(),
        )
    };
    raise(&mut open().unwrap(), 0..3);
    Standing::fold(&ledger).unwrap();
    let StoredSnapshot::Present(cut) =
        storage::read_snapshot(&snapshot_dir::<StandingFolds>(dir.path())).unwrap()
    else {
        panic!("the fold cut no snapshot");
    };
    let segment = storage::ledger_segments_at(&ledger).unwrap().remove(0);
    let bytes = std::fs::read(&segment).unwrap();
    let lines: Vec<&[u8]> = bytes.split_inclusive(|held| *held == b'\n').collect();
    let (sealed, open_segment) = lines.split_at(usize::try_from(cut.seq().value()).unwrap());
    let mut sealed = sealed.concat();
    let at = sealed
        .windows(4)
        .position(|held| held == b"\"t\":")
        .unwrap()
        + 4;
    assert!(at < lines[0].len(), "the first line carries no timestamp");
    sealed[at] = if sealed[at] == b'1' { b'2' } else { b'1' };
    std::fs::write(&segment, sealed).unwrap();
    std::fs::write(
        ledger.join(format!("ledger-{:020}.jsonl", cut.seq().value())),
        open_segment.concat(),
    )
    .unwrap();

    let refused = open().map(|_| ());

    assert_eq!(refused, Err(storage::LineFault::ChainBreak.into_ax(2)));
}
