// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::path::Path;
use std::sync::{Arc, Barrier};

use kernel::{Address, B3Hash, RunId, TimeMs};

use super::super::provenance::{ModelChoice, Provenance};
use super::*;

fn writer(n: u8, room: &str) -> Provenance {
    Provenance::new(
        RunId::parse(&format!("018f5b2a-0000-7000-8000-0000000000{n:02}")).unwrap(),
        Address::parse(room).unwrap(),
        B3Hash::digest(b"a city"),
        ModelChoice {
            id: "test-model".to_owned(),
            effort: None,
        },
    )
}

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

fn base_oid(commit: &kernel::event::record::Commit) -> String {
    commit.oid.to_string()
}

#[test]
fn writers_racing_for_the_base_make_exactly_one() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().to_path_buf();
    write(&root, "work/one/file.txt", "a");
    Checkpoint::open(&root).unwrap();
    let racers: u8 = 4;
    let start = Arc::new(Barrier::new(usize::from(racers)));
    let handles: Vec<_> = (1..=racers)
        .map(|n| {
            let root = root.clone();
            let start = Arc::clone(&start);
            std::thread::spawn(move || {
                let of = writer(n, "work/one");
                let mut handle = Checkpoint::open(&root).unwrap();
                start.wait();
                handle
                    .ensure_base(&["work/one".to_owned()], TimeMs::new(1_000), &of)
                    .unwrap()
                    .map(|base| base_oid(&base))
            })
        })
        .collect();
    let made: Vec<String> = handles
        .into_iter()
        .filter_map(|handle| handle.join().unwrap())
        .collect();
    assert_eq!(made.len(), 1);
    let head = git2::Repository::open(&root)
        .unwrap()
        .head()
        .unwrap()
        .target()
        .unwrap()
        .to_string();
    assert_eq!(made, vec![head]);
}
