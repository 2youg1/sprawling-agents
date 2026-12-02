// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::fs;

use super::*;
use crate::project_store::LocalProjectTrust;
use crate::project_store::content::record_paragraph;
use crate::publication::{ParagraphId, ParagraphVersion, PublicationTime};

const PERSONAL_NOTE: &str = "独立渠道核对时写的私人备注";
const OWN_DRAFT: &str = "侧门闭馆后亦可归还雨伞";
const OTHER_NOTE: &str = "这条备注只属于第二个项目";
const NOW: PublicationTime = PublicationTime(10);
const EXPIRES: PublicationTime = PublicationTime(20);

#[test]
fn paragraph_order_in_current_and_legacy_archives_uses_the_correct_source() -> Result<(), StoreError>
{
    let directory = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let phrase = SecretString::from("a synthetic archived reading order fixture");
    let mut store = ProjectStore::create(&directory.path().join("source.db"), &phrase)?;
    let plan = store.create_plan("Reading order")?;
    let page = store.create_page(plan.id, "Passages", [store.device()].into())?;
    for (id, revision, body) in [
        (200, 1, "First"),
        (100, 1, "Second"),
        (200, 2, "Revised first"),
    ] {
        store.change(|db, authority, _| {
            record_paragraph(
                db,
                authority,
                (page.id, ParagraphId(id), ParagraphVersion(revision)),
                body,
            )
        })?;
    }
    let backup_path = directory.path().join("order.backup");
    store.export_backup(&backup_path, &phrase, BackupNotes::Exclude)?;
    drop(store);

    let archive = database::unlocked(&backup_path, &phrase)?;
    archive.execute(
        "UPDATE paragraphs SET rowid = rowid + 1000 WHERE id = ?1",
        [200_u128.to_be_bytes()],
    )?;
    drop(archive);
    let bodies = |store: &ProjectStore| -> Result<Vec<String>, StoreError> {
        Ok(store
            .list_paragraphs(page.id)?
            .into_iter()
            .map(|p| p.body)
            .collect())
    };
    let current = ProjectStore::restore_backup(
        &backup_path,
        &directory.path().join("current.db"),
        &phrase,
        &phrase,
    )?;
    assert_eq!(bodies(&current)?, ["Revised first", "Second"]);
    drop(current);

    let archive = database::unlocked(&backup_path, &phrase)?;
    archive.execute_batch("DROP TABLE paragraph_positions; PRAGMA user_version = 1;")?;
    drop(archive);
    let original_bytes = fs::read(&backup_path).map_err(|_| StoreError::Storage)?;
    let legacy = ProjectStore::restore_backup(
        &backup_path,
        &directory.path().join("legacy.db"),
        &phrase,
        &phrase,
    )?;
    assert_eq!(bodies(&legacy)?, ["Second", "Revised first"]);
    assert_eq!(
        fs::read(&backup_path).map_err(|_| StoreError::Storage)?,
        original_bytes
    );
    Ok(())
}

#[test]
fn backup_is_encrypted_and_only_includes_notes_when_selected() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let source_path = dir.path().join("source.db");
    let default_path = dir.path().join("default archive.kasanagi");
    let personal_path = dir.path().join("personal archive.kasanagi");
    let store_key = SecretString::from("Project 独立测试口令");
    let archive_key = SecretString::from("归档的 ' 另一组测试口令");
    let restore_key = SecretString::from("恢复后重新加密的口令");
    let mut source = ProjectStore::create(&source_path, &store_key)?;
    let mut other = ProjectStore::create(&dir.path().join("other.db"), &store_key)?;
    source.set_identity_note(source.device(), Some(PERSONAL_NOTE))?;
    other.set_identity_note(other.device(), Some(OTHER_NOTE))?;
    assert!(matches!(
        source.set_identity_note(other.device(), Some(OTHER_NOTE)),
        Err(StoreError::WrongProject),
    ));
    let plan = source.create_plan("归还指南")?;
    let page = source.create_page(plan.id, "交接安排", BTreeSet::from([source.device()]))?;
    let paragraph = source.add_paragraph(page.id, "入口登记")?;
    let draft = source.create_draft(paragraph.anchor, OWN_DRAFT)?;
    other.create_plan(OTHER_NOTE)?;

    source.export_backup(&default_path, &archive_key, BackupNotes::default())?;
    source.export_backup(&personal_path, &archive_key, BackupNotes::Include)?;
    assert_eq!(
        source.identity_note(source.device())?.as_deref(),
        Some(PERSONAL_NOTE)
    );
    for archive in [&default_path, &personal_path] {
        require_self_contained(archive)?;
        let bytes = fs::read(archive).map_err(|_| StoreError::Storage)?;
        assert!(!bytes.starts_with(b"SQLite format 3\0"));
        for marker in [PERSONAL_NOTE, OWN_DRAFT, OTHER_NOTE] {
            assert!(
                !bytes
                    .windows(marker.len())
                    .any(|window| window == marker.as_bytes())
            );
        }
        assert!(matches!(
            ProjectStore::open(archive, &archive_key),
            Err(StoreError::BadPassphraseOrFormat)
        ));
    }

    let default = ProjectStore::restore_backup(
        &default_path,
        &dir.path().join("default restored.db"),
        &archive_key,
        &restore_key,
    )?;
    let personal = ProjectStore::restore_backup(
        &personal_path,
        &dir.path().join("personal restored.db"),
        &archive_key,
        &restore_key,
    )?;
    assert_eq!(default.device(), source.device());
    assert_eq!(personal.device(), source.device());
    assert!(!has_notes_table(&default.conn)?);
    assert_eq!(default.identity_note(source.device())?, None);
    assert_eq!(
        personal.identity_note(source.device())?.as_deref(),
        Some(PERSONAL_NOTE)
    );
    assert!(matches!(
        personal.identity_note(other.device()),
        Err(StoreError::WrongProject)
    ));
    let [only] = personal
        .list_plans()?
        .try_into()
        .map_err(|_| StoreError::Storage)?;
    let only: crate::project_store::Plan = only;
    assert_eq!(only.id, plan.id);
    assert_eq!(personal.load_draft(draft.id)?.body, OWN_DRAFT);
    assert_eq!(default.load_draft(draft.id)?.body, OWN_DRAFT);
    Ok(())
}

#[test]
fn restore_rejects_wrong_secret_and_leaves_existing_files_intact() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let source_path = dir.path().join("source");
    let archive = dir.path().join("archive");
    let target = dir.path().join("restore");
    let store_key = SecretString::from("活动 Project 测试口令");
    let archive_key = SecretString::from("私有备份测试口令");
    let mut source = ProjectStore::create(&source_path, &store_key)?;
    source.export_backup(&archive, &archive_key, BackupNotes::Exclude)?;
    let expected_file = fs::read(&archive).map_err(|_| StoreError::Storage)?;
    assert!(matches!(
        source.export_backup(&archive, &store_key, BackupNotes::Include),
        Err(StoreError::Exists)
    ));
    assert!(expected_file == fs::read(&archive).map_err(|_| StoreError::Storage)?);
    assert!(matches!(
        ProjectStore::restore_backup(&archive, &target, &store_key, &store_key),
        Err(StoreError::BadPassphraseOrFormat)
    ));
    assert!(!target.exists());

    fs::write(&target, b"existing user file").map_err(|_| StoreError::Storage)?;
    assert!(matches!(
        ProjectStore::restore_backup(&archive, &target, &archive_key, &store_key),
        Err(StoreError::Exists)
    ));
    assert_eq!(
        fs::read(&target).map_err(|_| StoreError::Storage)?,
        b"existing user file"
    );
    fs::write(dir.path().join("archive-wal"), b"synthetic WAL file")
        .map_err(|_| StoreError::Storage)?;
    assert!(matches!(
        ProjectStore::restore_backup(
            &archive,
            &dir.path().join("rejected"),
            &archive_key,
            &store_key
        ),
        Err(StoreError::BadPassphraseOrFormat)
    ));
    assert!(!dir.path().join("rejected").exists());
    Ok(())
}

#[test]
fn restored_copy_requires_the_separate_current_checkpoint() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let source_path = dir.path().join("source");
    let archive = dir.path().join("archive");
    let restored_path = dir.path().join("restore");
    let older_path = dir.path().join("old restore");
    let guarded_path = dir.path().join("guarded restore");
    let trust = LocalProjectTrust::in_test_directory(&dir.path().join("authority"))?;
    let store_key = SecretString::from("可信存储测试口令");
    let archive_key = SecretString::from("独立备份测试口令");
    let mut store = ProjectStore::create_with_trust(&source_path, &store_key, &trust)?;
    let offer = store.issue_invitation(NOW, EXPIRES)?;
    let enrollment = crate::project_store::PendingEnrollment::prepare(
        &offer,
        &store.device().fingerprint(),
        NOW,
    )?;
    store.accept_enrollment(enrollment.request_card(), &enrollment.fingerprint(), NOW)?;
    store.export_backup(&archive, &archive_key, BackupNotes::Exclude)?;

    let mut restored =
        ProjectStore::restore_backup(&archive, &restored_path, &archive_key, &store_key)?;
    assert!(restored.is_cache_only());
    assert!(matches!(
        restored.issue_invitation(NOW, EXPIRES),
        Err(StoreError::AuthorityRequired)
    ));
    assert!(matches!(
        restored.export_backup(
            &dir.path().join("forbidden"),
            &archive_key,
            BackupNotes::Include
        ),
        Err(StoreError::AuthorityRequired)
    ));
    drop(restored);
    assert!(matches!(
        ProjectStore::open_with_trust(&restored_path, &store_key, &trust),
        Err(StoreError::Busy)
    ));
    assert!(matches!(
        trust.restore_backup(&archive, &guarded_path, &archive_key, &store_key),
        Err(StoreError::Busy)
    ));
    assert!(!guarded_path.exists());
    drop(store);

    let guarded = trust.restore_backup(&archive, &guarded_path, &archive_key, &store_key)?;
    assert!(guarded.is_cache_only());
    drop(guarded);

    let mut current = ProjectStore::open_with_trust(&restored_path, &store_key, &trust)?;
    assert!(current.can_manage_membership());
    let member = current
        .verified_members()?
        .into_iter()
        .find(|key| *key != current.device())
        .ok_or(StoreError::NotFound)?;
    current.remove_member(member)?;
    drop(current);

    let stale = ProjectStore::restore_backup(&archive, &older_path, &archive_key, &store_key)?;
    assert!(stale.verified_members()?.contains(&member));
    drop(stale);
    assert!(matches!(
        ProjectStore::open_with_trust(&older_path, &store_key, &trust),
        Err(StoreError::TrustMismatch)
    ));
    let replacement_device =
        LocalProjectTrust::in_test_directory(&dir.path().join("other authority"))?;
    assert!(matches!(
        ProjectStore::open_with_trust(&older_path, &store_key, &replacement_device),
        Err(StoreError::TrustUnavailable)
    ));

    ProjectStore::open_with_trust(&restored_path, &store_key, &trust)?.erase_local()?;
    let erased_path = dir.path().join("erased restore");
    assert!(matches!(
        trust.restore_backup(&archive, &erased_path, &archive_key, &store_key),
        Err(StoreError::TrustErased)
    ));
    assert!(!erased_path.exists());
    Ok(())
}
