// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;
use crate::project_store::LocalProjectTrust;
use crate::publication::PublicationTime;

const NOW: PublicationTime = PublicationTime(10);
const EXPIRES: PublicationTime = PublicationTime(20);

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
