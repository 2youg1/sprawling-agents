// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::super::*;
use crate::checkpoint::{Checkpoint, ModelChoice, Provenance};
use kernel::{Address, B3Hash, Effort, RunId, TimeMs};
use std::path::Path;

pub(crate) fn owner() -> Provenance {
    Provenance::new(
        RunId::CITY,
        Address::parse("lab/owner").unwrap(),
        B3Hash::digest(b"a city"),
        ModelChoice {
            id: "test-model".to_owned(),
            effort: Some(Effort::Low),
        },
    )
}

fn landing(t: u64, of: &Provenance, reviewed_by_person: bool) -> Landing<'_> {
    Landing {
        t: TimeMs::new(t),
        of,
        subject: "merge: node-1",
        reviewed_by_person,
    }
}

pub(crate) fn city(dir: &Path) -> Worktrees {
    std::fs::create_dir_all(dir.join("lab")).unwrap();
    std::fs::write(dir.join("lab").join("notes.md"), b"first\n").unwrap();
    let mut checkpoint = Checkpoint::open(dir).unwrap();
    checkpoint
        .ensure_base(&["lab".to_owned()], TimeMs::new(1_000), &owner())
        .unwrap();
    Worktrees::open(dir).unwrap()
}
pub(super) fn name(raw: &str) -> WorktreeName {
    WorktreeName::parse(raw).unwrap()
}

pub(crate) fn bulk_city(dir: &Path, files: u64) -> Worktrees {
    let bulk = dir.join("bulk");
    std::fs::create_dir_all(&bulk).unwrap();
    for i in 0..files {
        std::fs::write(bulk.join(format!("file-{i:04}.txt")), b"sixteen bytes ..").unwrap();
    }
    Checkpoint::open(dir)
        .unwrap()
        .ensure_base(&["bulk".to_owned()], TimeMs::new(1_000), &owner())
        .unwrap();
    Worktrees::open(dir).unwrap()
}

pub(crate) fn entries(root: &Path) -> u64 {
    let count = |dir: &Path| u64::try_from(std::fs::read_dir(dir).unwrap().count()).unwrap();
    count(root) + count(&root.join("bulk"))
}

#[test]
fn one_node_holds_one_tree_and_the_second_claim_is_refused_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let trees = city(dir.path());
    let held = trees.claim(&name("node-1"), &[]).unwrap();

    let err = trees.claim(&name("node-1"), &[]).unwrap_err();
    let ax = err.into_ax();
    assert_eq!(ax.code(), &kernel::AxCode::WorktreeBusy);
    assert!(ax.subject().contains("node-1"));
    assert!(ax.recovery().contains("release"));

    trees.release(held).unwrap();
    trees.claim(&name("node-1"), &[]).unwrap();
}

#[test]
fn a_verified_node_lands_in_the_city_and_a_stale_one_is_sent_back() {
    let dir = tempfile::tempdir().unwrap();
    let trees = city(dir.path());
    let lease = trees.claim(&name("node-1"), &[]).unwrap();
    std::fs::write(
        lease.path().join("lab").join("notes.md"),
        b"from the node\n",
    )
    .unwrap();
    Checkpoint::open(lease.path())
        .unwrap()
        .land(&[], TimeMs::new(2_000), &owner(), "checkpoint: lab")
        .unwrap();

    trees
        .plan_merge(lease.name())
        .unwrap()
        .apply(&landing(5_000, &owner(), false))
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.path().join("lab").join("notes.md")).unwrap(),
        "from the node\n",
        "the city works on what the node produced"
    );

    let stale = trees.claim(&name("node-2"), &[]).unwrap();
    std::fs::write(dir.path().join("lab").join("other.md"), b"trunk moved\n").unwrap();
    Checkpoint::open(dir.path())
        .unwrap()
        .land(&[], TimeMs::new(3_000), &owner(), "checkpoint: lab")
        .unwrap();
    std::fs::write(stale.path().join("lab").join("notes.md"), b"stale work\n").unwrap();
    Checkpoint::open(stale.path())
        .unwrap()
        .land(&[], TimeMs::new(4_000), &owner(), "checkpoint: lab")
        .unwrap();

    let candidate = trees
        .repo
        .find_branch(stale.name().as_str(), git2::BranchType::Local)
        .unwrap()
        .get()
        .target()
        .unwrap();
    let point = kernel::GitOid::parse(&candidate.to_string()).unwrap();
    let err = trees
        .plan_reviewed(stale.name(), &point)
        .unwrap_err()
        .into_ax();
    assert_eq!(err.code(), &kernel::AxCode::VersionConflict);
    let crate::ReviewPlan::Renewed(renewed) = trees.prepare_review(stale.name(), &point).unwrap()
    else {
        panic!("an advanced trunk needs a fresh reviewed snapshot");
    };
    assert_ne!(point, renewed);
    let crate::ReviewPlan::Ready(plan) = trees.prepare_review(stale.name(), &renewed).unwrap()
    else {
        panic!("the refreshed candidate includes this trunk");
    };
    assert_eq!(plan.commit(), renewed.to_string());
    let snapshot = trees.commit_at(&renewed).unwrap().tree().unwrap();
    for path in ["lab/notes.md", "lab/other.md"] {
        assert!(snapshot.get_path(Path::new(path)).is_ok());
    }
    trees
        .plan_completed(stale.name(), &point)
        .unwrap()
        .apply(&landing(6_000, &owner(), false))
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.path().join("lab/notes.md")).unwrap(),
        "stale work\n"
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("lab/other.md")).unwrap(),
        "trunk moved\n"
    );
}

#[test]
fn a_merge_lands_as_a_two_parent_commit_carrying_the_merging_runs_trailers() {
    let dir = tempfile::tempdir().unwrap();
    let trees = city(dir.path());
    let lease = trees.claim(&name("node-1"), &[]).unwrap();
    std::fs::write(lease.path().join("lab").join("notes.md"), b"from node\n").unwrap();
    Checkpoint::open(lease.path())
        .unwrap()
        .land(&[], TimeMs::new(2_000), &owner(), "checkpoint: lab")
        .unwrap();

    trees
        .plan_merge(lease.name())
        .unwrap()
        .apply(&landing(5_000, &owner(), false))
        .unwrap();

    let repo = git2::Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    assert_eq!(head.parent_count(), 2, "a merge has two parents");
    let message = head.message().unwrap();
    assert!(message.starts_with("merge: node-1\n\n"), "{message}");
    for trailer in [
        "Sprawling-Run: ",
        "Sprawling-Actor: lab/owner",
        "Sprawling-Model: test-model",
        "Sprawling-Effort: low",
        "Sprawling-City: ",
    ] {
        assert!(
            message.contains(trailer),
            "{trailer} missing from {message}"
        );
    }
    assert!(
        !message.contains("Reviewed-by:"),
        "nobody claimed to have looked: {message}"
    );
}

#[test]
fn a_person_who_looked_is_named_from_the_repositorys_own_config() {
    let dir = tempfile::tempdir().unwrap();
    let trees = city(dir.path());
    {
        let repo = git2::Repository::open(dir.path()).unwrap();
        let mut config = repo.config().unwrap();
        config.set_str("user.name", "Ada Lovelace").unwrap();
        config.set_str("user.email", "ada@example.org").unwrap();
    }
    let lease = trees.claim(&name("node-1"), &[]).unwrap();
    std::fs::write(lease.path().join("lab").join("notes.md"), b"from node\n").unwrap();
    Checkpoint::open(lease.path())
        .unwrap()
        .land(&[], TimeMs::new(2_000), &owner(), "checkpoint: lab")
        .unwrap();
    trees
        .plan_merge(lease.name())
        .unwrap()
        .apply(&landing(5_000, &owner(), true))
        .unwrap();

    let repo = git2::Repository::open(dir.path()).unwrap();
    let message = repo
        .head()
        .unwrap()
        .peel_to_commit()
        .unwrap()
        .message()
        .unwrap()
        .to_owned();
    assert!(
        message.contains("Reviewed-by: Ada Lovelace <ada@example.org>\n"),
        "{message}"
    );
}

#[test]
fn the_citys_git_reads_its_repository_config_and_no_file_of_the_users() {
    let dir = tempfile::tempdir().unwrap();
    let trees = city(dir.path());
    let lease = trees.claim(&name("node-1"), &[]).unwrap();
    let tree = trees.repo.find_worktree(lease.name().as_str()).unwrap();
    let handles = [
        trees.repo.config().unwrap(),
        super::open_tree(&tree).unwrap().config().unwrap(),
    ];
    let levels: std::collections::BTreeSet<String> = handles
        .iter()
        .flat_map(|config| {
            let mut levels = Vec::new();
            let mut entries = config.entries(None).unwrap();
            while let Some(entry) = entries.next() {
                levels.push(format!("{:?}", entry.unwrap().level()));
            }
            levels
        })
        .collect();
    assert_eq!(
        levels,
        std::collections::BTreeSet::from(["Local".to_owned()])
    );
}
