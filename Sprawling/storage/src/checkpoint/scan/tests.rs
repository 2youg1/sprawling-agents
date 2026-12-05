// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::provenance::{ModelChoice, Provenance};
use super::*;
use kernel::{Address, B3Hash, Effort, RunId};
use std::path::Path;

fn resident() -> Provenance {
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
fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, body).unwrap();
}

#[test]
fn a_staged_secret_refuses_the_commit_and_never_echoes_it() {
    let tmp = tempfile::tempdir().unwrap();
    let token = ["sk-ant-api03-", "Zx9yQ2mK4pL7", "vB1nC5tR8sD3"].concat();
    write(tmp.path(), "work/leak.env", &format!("KEY={token}"));
    let mut checkpoint = Checkpoint::open(tmp.path()).unwrap();
    let err = match checkpoint.wave_pre(&["work".to_owned()], TimeMs::new(0), &resident()) {
        Err(err) => err,
        Ok(_) => panic!("a staged secret must refuse the commit"),
    };
    let rendered = err.to_string();
    assert!(rendered.contains("work/leak.env"), "{rendered}");
    assert!(
        rendered.contains("work/leak.env:1:") && rendered.contains("(anthropic)"),
        "the refusal names the line and the reason: {rendered}"
    );
    assert!(
        !rendered.contains(&token) && !rendered.contains("Zx9yQ2mK4pL7"),
        "positions only, never the bytes: {rendered}"
    );
    let ax = err.into_ax();
    assert_eq!(*ax.code(), kernel::AxCode::SecretEgress);
}

#[test]
fn an_entropy_allowlist_is_file_exact_and_never_exempts_a_known_shape() {
    let tmp = tempfile::tempdir().unwrap();
    let token = ["Zx9yQ2mK4pL7", "vB1nC5tR8sD3"].concat();
    write(tmp.path(), "work/SPEC.md", &format!("Example: {token}\n"));
    let allowed = [Address::parse("work/SPEC.md").unwrap()]
        .into_iter()
        .collect();
    let mut checkpoint = Checkpoint::open(tmp.path())
        .unwrap()
        .with_entropy_allowlist(allowed);
    let payload = checkpoint
        .wave_pre(&["work".to_owned()], TimeMs::new(0), &resident())
        .unwrap();
    assert!(!payload.as_map().contains_key("withheld"));

    let known = ["sk-ant-api03-", "Zx9yQ2mK4pL7", "vB1nC5tR8sD3"].concat();
    write(tmp.path(), "work/SPEC.md", &format!("KEY={known}\n"));
    let refused = checkpoint.wave_pre(&["work".to_owned()], TimeMs::new(1_000), &resident());
    assert!(matches!(refused, Err(StorageError::SecretEgress(_))));
}

#[test]
fn a_change_made_before_a_restart_is_still_read_after_it() {
    let tmp = tempfile::tempdir().unwrap();
    write(tmp.path(), "work/clean.md", "nothing here");
    let mut first = Checkpoint::open(tmp.path()).unwrap();
    first
        .ensure_base(&["work".to_owned()], TimeMs::new(0), &resident())
        .unwrap();
    first
        .wave_pre(&["work".to_owned()], TimeMs::new(1_000), &resident())
        .unwrap();
    let token = ["sk-ant-api03-", "Zx9yQ2mK4pL7", "vB1nC5tR8sD3"].concat();
    write(tmp.path(), "work/leak.env", &format!("KEY={token}"));
    drop(first);
    let mut second = Checkpoint::open(tmp.path()).unwrap();
    let outcome = second.wave_pre(&["work".to_owned()], TimeMs::new(2_000), &resident());
    let err = match outcome {
        Err(err) => err,
        Ok(_) => panic!("the restart lost the scan of what changed before it"),
    };
    let rendered = err.to_string();
    assert!(rendered.contains("work/leak.env"), "{rendered}");
    assert!(!rendered.contains(&token), "positions only: {rendered}");
}

fn lose_the_object_of(root: &Path, rel: &str) {
    let id = git2::Repository::open(root)
        .unwrap()
        .index()
        .unwrap()
        .get_path(Path::new(rel), 0)
        .unwrap()
        .id
        .to_string();
    let (dir, file) = id.split_at(2);
    std::fs::remove_file(root.join(".git").join("objects").join(dir).join(file)).unwrap();
}

#[test]
fn a_staged_blob_the_scan_cannot_read_refuses_the_checkpoint() {
    let first = tempfile::tempdir().unwrap();
    write(first.path(), "work/a.md", "a");
    let mut checkpoint = Checkpoint::open(first.path()).unwrap();
    checkpoint.stage_scopes(&["work".to_owned()]).unwrap();
    lose_the_object_of(first.path(), "work/a.md");
    let on_first = checkpoint.scan_staged(&["work".to_owned()]);

    let later = tempfile::tempdir().unwrap();
    write(later.path(), "work/a.md", "a");
    let mut checkpoint = Checkpoint::open(later.path()).unwrap();
    checkpoint
        .ensure_base(&["work".to_owned()], TimeMs::new(0), &resident())
        .unwrap();
    write(later.path(), "work/b.md", "b");
    checkpoint.stage_scopes(&["work".to_owned()]).unwrap();
    lose_the_object_of(later.path(), "work/b.md");
    let on_later = checkpoint.scan_staged(&["work".to_owned()]);

    let refused = |result: Result<Vec<CheckpointFinding>, StorageError>| matches!(result, Err(StorageError::Checkpoint { op, .. }) if op == "scan a staged file");
    assert_eq!((refused(on_first), refused(on_later)), (true, true));
}
