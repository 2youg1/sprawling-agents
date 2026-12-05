// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

#[test]
fn two_writers_of_one_document_do_not_overwrite_each_other() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("CONFIG.toml");
    replace(&path, b"0").unwrap();

    let raise = || {
        for _ in 0..200 {
            edit(&path, |held| {
                let held_count: u32 = std::fs::read_to_string(&path).unwrap().parse().unwrap();
                held.replace(format!("{}", held_count + 1).as_bytes())
            })
            .unwrap();
        }
    };
    std::thread::scope(|scope| {
        scope.spawn(raise);
        scope.spawn(raise);
    });

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "400",
        "a change was read, decided on, and then written over"
    );
}

#[test]
fn a_revision_reads_the_bytes_on_disk_and_holds_the_lock_while_it_decides() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.md");
    let first = revise(&path, |held, on_disk| {
        held.replace(b"0")?;
        Ok(on_disk.to_vec())
    })
    .unwrap();
    assert_eq!(first, b"");

    let raise = || {
        for _ in 0..200 {
            revise(&path, |held, on_disk| {
                let count: u32 = std::str::from_utf8(on_disk).unwrap().parse().unwrap();
                held.replace(format!("{}", count + 1).as_bytes())
            })
            .unwrap();
        }
    };
    std::thread::scope(|scope| {
        scope.spawn(raise);
        scope.spawn(raise);
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "400");
}
