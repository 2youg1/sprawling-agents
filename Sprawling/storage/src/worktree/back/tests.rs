// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use kernel::GitOid;
use std::path::Path;

fn commit(repo: &git2::Repository, body: &str) -> GitOid {
    let dir = repo.workdir().unwrap().to_path_buf();
    std::fs::write(dir.join("notes.md"), body).unwrap();
    let mut index = repo.index().unwrap();
    index.add_path(Path::new("notes.md")).unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
    let sig = git2::Signature::now("city", "city@example.invalid").unwrap();
    let parent = repo.head().ok().map(|h| h.peel_to_commit().unwrap());
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    let oid = repo
        .commit(Some("HEAD"), &sig, &sig, body, &tree, &parents)
        .unwrap();
    GitOid::parse(&oid.to_string()).unwrap()
}

fn city(dir: &Path) -> (Worktrees, GitOid, GitOid) {
    let repo = git2::Repository::init(dir).unwrap();
    repo.config()
        .unwrap()
        .set_bool("core.autocrlf", false)
        .unwrap();
    let first = commit(&repo, "first\n");
    let second = commit(&repo, "second\n");
    (Worktrees::open(dir).unwrap(), first, second)
}

fn name(raw: &str) -> WorktreeName {
    WorktreeName::parse(raw).unwrap()
}

fn read(root: &Path) -> String {
    std::fs::read_to_string(root.join("notes.md")).unwrap()
}

#[test]
fn restoring_through_a_hard_link_leaves_the_linked_file_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let (trees, first, _) = city(dir.path());
    let mine = trees.claim(&name("node-1"), &[]).unwrap();
    let theirs = trees.claim(&name("node-2"), &[]).unwrap();
    std::fs::remove_file(mine.path().join("notes.md")).unwrap();
    std::fs::hard_link(theirs.path().join("notes.md"), mine.path().join("notes.md")).unwrap();

    let restored = trees.restore_file(&mine, &first, Path::new("notes.md"));

    let theirs_now = read(theirs.path());
    if restored.is_ok() {
        assert_eq!(
            (read(mine.path()), theirs_now),
            ("first\n".to_owned(), "second\n".to_owned())
        );
    } else {
        assert_eq!(theirs_now, "second\n".to_owned(), "{restored:?}");
    }
}
