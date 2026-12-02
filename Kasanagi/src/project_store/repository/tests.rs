// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;

use secrecy::SecretString;

use super::*;
use crate::project_store::LocalProjectTrust;

const FIRST: &str = "0123456789012345678901234567890123456789";
const SECOND: &str = "9876543210987654321098765432109876543210";

fn repository(path: PathBuf) -> io::Result<PathBuf> {
    let refs = path.join(".git/refs/heads");
    fs::create_dir_all(&refs)?;
    fs::write(path.join(".git/HEAD"), "ref: refs/heads/private-branch\n")?;
    fs::write(refs.join("private-branch"), format!("{FIRST}\n"))?;
    fs::write(path.join(".git/config"), "private remote and author marker")?;
    fs::write(path.join("local-secret.md"), "ordinary worktree marker")?;
    Ok(path)
}

#[test]
fn repository_review_binds_one_checkout_and_records_only_approved_metadata()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let checkout = repository(directory.path().join("checkout-folder-marker"))?;
    let other = repository(directory.path().join("another-checkout"))?;
    let database = directory.path().join("project.db");
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("authority"))?;
    let password = SecretString::from("test fixture only");
    let mut store = ProjectStore::create_with_trust(&database, &password, &trust)?;
    let plan = store.create_plan("Project for a checkout")?;
    let page = store.create_page(
        plan.id,
        "Git updates",
        [store.device()].into_iter().collect(),
    )?;
    let plain = store.add_paragraph(page.id, FIRST)?;
    assert_eq!(store.approved_repository_commit(plain.anchor)?, None);
    let preview = store.preview_repository(page.id, &checkout)?;
    assert_eq!(preview.commit(), Some(FIRST));
    assert_eq!(preview.readers(), &[store.device()].into_iter().collect());
    for marker in [
        "private-branch",
        "checkout-folder-marker",
        "ordinary worktree marker",
        "private remote and author marker",
    ] {
        assert!(!preview.summary().contains(marker));
    }
    let committed = store.import_repository(&preview)?;
    assert_eq!(committed.body, preview.summary());
    assert_eq!(
        store
            .approved_repository_commit(committed.anchor)?
            .as_deref(),
        Some(FIRST)
    );
    assert!(matches!(
        store.import_repository(&preview),
        Err(RepositoryError::ReviewChanged)
    ));
    drop(store);
    let mut store = ProjectStore::open_with_trust(&database, &password, &trust)?;
    assert!(matches!(
        store.preview_repository(page.id, &other),
        Err(RepositoryError::DifferentCheckout)
    ));
    let current = store.preview_repository(page.id, &checkout)?;
    fs::write(
        checkout.join(".git/refs/heads/private-branch"),
        format!("{SECOND}\n"),
    )?;
    assert!(matches!(
        store.import_repository(&current),
        Err(RepositoryError::ReviewChanged)
    ));
    let current = store.preview_repository(page.id, &checkout)?;
    let updated = store.import_repository(&current)?;
    assert_eq!(
        store.approved_repository_commit(updated.anchor)?.as_deref(),
        Some(SECOND)
    );
    let edited = store.replace_paragraph(updated.anchor, "Human edit")?;
    assert_eq!(store.approved_repository_commit(edited.anchor)?, None);
    let listed = store.list_paragraphs(page.id)?;
    assert_eq!(
        listed
            .iter()
            .map(|paragraph| paragraph.anchor.paragraph)
            .collect::<Vec<_>>(),
        [
            plain.anchor.paragraph,
            committed.anchor.paragraph,
            updated.anchor.paragraph
        ]
    );
    Ok(())
}

#[test]
fn repository_status_supports_packed_and_detached_refs_with_exact_folder_selection()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let root = repository(directory.path().join("checkout"))?;
    let child = root.join("nested");
    fs::create_dir(&child)?;
    assert!(matches!(
        Checkout::open(&child),
        Err(RepositoryError::Unavailable)
    ));
    fs::write(child.join(".git"), "gitdir: ../.git\n")?;
    assert!(matches!(
        Checkout::open(&child),
        Err(RepositoryError::Unavailable)
    ));
    let checkout = Checkout::open(&root)?;
    fs::remove_file(root.join(".git/refs/heads/private-branch"))?;
    fs::write(
        root.join(".git/packed-refs"),
        format!("# pack-refs\n{FIRST} refs/heads/private-branch\n"),
    )?;
    assert_eq!(checkout.revision()?.commit.as_deref(), Some(FIRST));
    fs::write(root.join(".git/HEAD"), format!("{SECOND}\n"))?;
    fs::write(root.join(".git/MERGE_HEAD"), format!("{FIRST}\n"))?;
    let revision = checkout.revision()?;
    assert_eq!(revision.commit.as_deref(), Some(SECOND));
    assert!(revision.summary().contains("Detached HEAD"));
    assert!(revision.summary().contains("Git operation: Merge"));
    Ok(())
}
