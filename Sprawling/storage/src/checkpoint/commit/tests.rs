// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::provenance::{ModelChoice, Provenance};
use super::*;
use kernel::{Address, B3Hash, Effort, RunId};

pub(crate) fn resident() -> Provenance {
    Provenance::new(
        RunId::parse("018f5b2a-0000-7000-8000-000000000001").unwrap(),
        Address::parse("work/resident").unwrap(),
        B3Hash::digest(b"a city"),
        ModelChoice {
            id: "test-model".to_owned(),
            effort: Some(Effort::Medium),
        },
    )
}

pub(super) fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
}
pub(super) fn oid_of(payload: &Payload) -> String {
    serde_json::to_value(payload).unwrap()["oid"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a14_the_checkpoint_precedes_the_deletion_it_restores() {
    let tmp = tempfile::tempdir().unwrap();
    write(tmp.path(), "work/keep.txt", "kept");
    write(tmp.path(), "work/doomed.txt", "about to go");
    let mut checkpoint = Checkpoint::open(tmp.path()).unwrap();

    let pre = checkpoint
        .wave_pre(
            &["work".to_owned()],
            TimeMs::new(1_700_000_000_000),
            &resident(),
        )
        .unwrap();
    let pre_oid = oid_of(&pre);
    let files = serde_json::to_value(&pre).unwrap();
    assert_eq!(files["files"].as_array().unwrap().len(), 2);

    std::fs::remove_file(tmp.path().join("work/doomed.txt")).unwrap();

    let discards = checkpoint.wave_post(&pre_oid).unwrap();
    assert_eq!(discards.len(), 1);
    let value = serde_json::to_value(&discards[0]).unwrap();
    assert_eq!(value["paths"][0], "file:work/doomed.txt");
    assert_eq!(
        value["restoration"]["tracked"],
        format!("file:work/doomed.txt@{pre_oid}"),
        "the restoration names a commit that already exists"
    );
}

#[test]
fn repeated_checkpoints_name_the_tree_that_was_actually_written() {
    let tmp = tempfile::tempdir().unwrap();
    let mut checkpoint = Checkpoint::open(tmp.path()).unwrap();
    let mut write_and_read = |body, t| {
        write(tmp.path(), "work/page", body);
        let pre = checkpoint
            .wave_pre(&["work".to_owned()], TimeMs::new(t), &resident())
            .unwrap();
        let oid = git2::Oid::from_str(&oid_of(&pre)).unwrap();
        let tree = checkpoint.repo.find_commit(oid).unwrap().tree_id();
        assert_eq!(
            pre.as_map().get("tree"),
            Some(&serde_json::json!(tree.to_string()))
        );
        (oid, tree)
    };
    let a = write_and_read("one", 1_000);
    let b = write_and_read("one", 2_000);
    let c = write_and_read("two", 3_000);
    assert_ne!(a.0, b.0);
    assert_eq!(a.1, b.1);
    assert_ne!(b.1, c.1);
}
