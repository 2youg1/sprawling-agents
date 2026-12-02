// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::collections::BTreeSet;
use std::fs;

use super::*;
use crate::publication::{
    ParagraphId, ParagraphVersion, PublicationError, PublicationOutcome, PublicationRequest,
    PublicationTime,
};

const NOW: PublicationTime = PublicationTime(100);
const LATER: PublicationTime = PublicationTime(300);
const MARKER: &str = "请在闭馆前归还借来的雨伞。";

#[test]
fn encrypted_projects_preserve_device_and_refuse_wrong_keys() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let a_path = dir.path().join("a.kasanagi");
    let b_path = dir.path().join("b.kasanagi");
    let a_secret = SecretString::from("第一组的 ' 测试口令");
    let b_secret = SecretString::from("第二组测试口令");
    let mut a = ProjectStore::create(&a_path, &a_secret)?;
    let mut b = ProjectStore::create(&b_path, &b_secret)?;
    let a_project = a.project();
    let a_device = a.device();
    assert_ne!(a_project, b.project());
    assert_ne!(a_device, b.device());
    assert!(matches!(
        ProjectStore::open(&a_path, &a_secret),
        Err(StoreError::Busy)
    ));
    assert!(matches!(
        ProjectStore::create(&a_path, &a_secret),
        Err(StoreError::Exists)
    ));

    let plan = a.create_plan(MARKER)?;
    assert!(matches!(
        b.list_pages(plan.id),
        Err(StoreError::WrongProject)
    ));
    let other_plan = b.create_plan("只在另一个 Project 中保存")?;
    let page = a.create_page(plan.id, MARKER, BTreeSet::from([a_device]))?;
    let paragraph = a.add_paragraph(page.id, MARKER)?;
    let draft = a.create_draft(paragraph.anchor, MARKER)?;
    for file in [&a_path, &dir.path().join("a.kasanagi-wal")] {
        let bytes = fs::read(file).map_err(|_| StoreError::Storage)?;
        assert!(!bytes.is_empty());
        assert!(
            !bytes
                .windows(MARKER.len())
                .any(|window| window == MARKER.as_bytes())
        );
        assert!(!bytes.starts_with(b"SQLite format 3\0"));
    }
    drop(a);

    assert!(matches!(
        ProjectStore::open(&a_path, &b_secret),
        Err(StoreError::BadPassphraseOrFormat)
    ));
    assert!(matches!(
        ProjectStore::open_expected(&a_path, &a_secret, b.project()),
        Err(StoreError::WrongProject)
    ));
    let reopened = ProjectStore::open_expected(&a_path, &a_secret, a_project)?;
    assert_eq!(reopened.device(), a_device);
    assert_eq!(reopened.device().fingerprint(), a_device.fingerprint());
    assert_eq!(reopened.load_draft(draft.id)?.body, MARKER);
    assert_eq!(reopened.get_paragraph(paragraph.anchor)?.body, MARKER);
    drop(reopened);

    let recovered_path = dir.path().join("recovered.kasanagi");
    fs::copy(&a_path, &recovered_path).map_err(|_| StoreError::Storage)?;
    let recovered = ProjectStore::open_expected(&recovered_path, &a_secret, a_project)?;
    assert_eq!(recovered.device(), a_device);
    assert_eq!(recovered.load_draft(draft.id)?.body, MARKER);
    assert!(matches!(
        recovered.list_pages(other_plan.id),
        Err(StoreError::WrongProject)
    ));
    Ok(())
}

#[test]
fn changed_body_audience_and_anchor_require_new_review() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let secret = SecretString::from("仅供本地测试的通过口令");
    let mut store = ProjectStore::create(&dir.path().join("project"), &secret)?;
    let device = store.device();
    let second = ProjectDeviceKey::generate(store.project())?.public_key();
    store.register_verified_member(second)?;
    let plan = store.create_plan("雨天借伞")?;
    let page = store.create_page(plan.id, "闭馆后归还", BTreeSet::from([device]))?;
    let restricted = store.create_page(plan.id, "仅授权给另一设备", BTreeSet::from([second]))?;
    assert!(matches!(
        store.list_paragraphs(restricted.id),
        Err(StoreError::Publication(PublicationError::NotPageReader))
    ));
    assert_eq!(store.list_pages(plan.id)?.len(), 1);

    let paragraph = store.add_paragraph(page.id, "老人服务点")?;
    let draft = store.create_draft(paragraph.anchor, MARKER)?;
    let preview = store.preview_draft(draft.id, NOW, LATER)?;
    let cancelled = store.confirm_publish(&preview, NOW)?;
    store.cancel_publish(&cancelled)?;
    assert!(matches!(
        store.publish(&cancelled, NOW),
        Err(StoreError::Publication(PublicationError::InactiveIntent))
    ));
    let old = store.confirm_publish(&preview, NOW)?;
    store.update_draft(draft.id, "请暂缓归还")?;
    store.update_draft(draft.id, MARKER)?;
    assert!(matches!(
        store.publish(&old, NOW),
        Err(StoreError::DraftChanged)
    ));
    let revised = store.replace_paragraph(paragraph.anchor, "入口服务点")?;
    let [saved] = store
        .list_drafts(revised.anchor)?
        .try_into()
        .map_err(|_| StoreError::NotFound)?;
    let saved: Draft = saved;
    assert_eq!(saved.anchor, paragraph.anchor);
    assert!(matches!(
        store.preview_draft(draft.id, NOW, LATER),
        Err(StoreError::Publication(PublicationError::StaleAnchor))
    ));
    store.reanchor_draft(draft.id, revised.anchor)?;
    let preview = store.preview_draft(draft.id, NOW, LATER)?;
    store.replace_readers(page.id, BTreeSet::from([device, second]))?;
    assert!(matches!(
        store.confirm_publish(&preview, NOW),
        Err(StoreError::Publication(PublicationError::AudienceChanged))
    ));
    let preview = store.preview_draft(draft.id, NOW, LATER)?;
    assert_eq!(preview.readers(), &BTreeSet::from([device, second]));
    let pending = store.confirm_publish(&preview, NOW)?;
    assert!(matches!(
        store.publish(&pending, NOW)?,
        PublicationOutcome::Recorded(_)
    ));
    assert!(matches!(
        store.publish(&pending, LATER)?,
        PublicationOutcome::Replayed(_)
    ));
    let notes = store.list_notes(revised.anchor)?;
    let [note] = notes.as_slice() else {
        return Err(StoreError::NotFound);
    };
    assert_eq!(note.anchor, revised.anchor);
    assert_eq!(note.author, device);
    assert_eq!(note.body, MARKER);
    assert_eq!(outbox_count(&store)?, 1);
    Ok(())
}

#[test]
fn held_outbox_failure_rolls_back_note_and_receipt() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let path = dir.path().join("project");
    let secret = SecretString::from("回滚自动测试");
    let trust = LocalProjectTrust::in_test_directory(&dir.path().join("trust"))?;
    let mut store = ProjectStore::create_with_trust(&path, &secret, &trust)?;
    let plan = store.create_plan("借伞计划")?;
    let page = store.create_page(plan.id, "说明", BTreeSet::from([store.device()]))?;
    let paragraph = store.add_paragraph(page.id, "原文")?;
    let draft = store.create_draft(paragraph.anchor, MARKER)?;
    let preview = store.preview_draft(draft.id, NOW, LATER)?;
    let pending = store.confirm_publish(&preview, NOW)?;

    store.conn.execute_batch(
        "CREATE TEMP TRIGGER fail_queue BEFORE INSERT ON held_outbox
         BEGIN SELECT RAISE(ABORT, 'transaction test'); END;",
    )?;
    assert!(matches!(
        store.publish(&pending, NOW),
        Err(StoreError::Storage)
    ));
    assert_eq!(outbox_count(&store)?, 0);
    assert!(store.list_notes(paragraph.anchor)?.is_empty());
    assert!(!store.load_draft(draft.id)?.published);
    drop(store);

    let mut reopened = ProjectStore::open_with_trust(&path, &secret, &trust)?;
    assert!(matches!(
        reopened.publish(&pending, NOW),
        Err(StoreError::ReviewRequired)
    ));
    let preview = reopened.preview_draft(draft.id, NOW, LATER)?;
    let pending = reopened.confirm_publish(&preview, NOW)?;
    assert!(matches!(
        reopened.publish(&pending, NOW)?,
        PublicationOutcome::Recorded(_)
    ));
    assert!(matches!(
        reopened.publish(&pending, NOW)?,
        PublicationOutcome::Replayed(_)
    ));
    assert_eq!(outbox_count(&reopened)?, 1);
    Ok(())
}

#[test]
fn an_oversized_body_remains_editable_and_creates_no_publication_records() -> Result<(), StoreError>
{
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let secret = SecretString::from("仅供本地测试的边注大小口令");
    let mut store = ProjectStore::create(&dir.path().join("project"), &secret)?;
    let plan = store.create_plan("借伞计划")?;
    let page = store.create_page(plan.id, "说明", BTreeSet::from([store.device()]))?;
    let anchor = store.add_paragraph(page.id, "原文")?.anchor;
    let draft = store.create_draft(anchor, "")?;
    assert!(matches!(
        store.preview_draft(draft.id, NOW, LATER),
        Err(StoreError::InvalidNoteBody)
    ));
    let draft = store.update_draft(draft.id, MARKER)?;
    let preview = store.preview_draft(draft.id, NOW, LATER)?;
    let oversized = "x".repeat(64 * 1024);
    store.conn.execute(
        "UPDATE drafts SET body=?1 WHERE id=?2",
        rusqlite::params![&oversized, draft.id.id.to_be_bytes()],
    )?;
    assert!(matches!(
        store.confirm_publish(&preview, NOW),
        Err(StoreError::InvalidNoteBody)
    ));
    assert!(matches!(
        store.preview_draft(draft.id, NOW, LATER),
        Err(StoreError::InvalidNoteBody)
    ));

    let instance = store.instance;
    let old_confirmation = store.change(|_, authority, device| {
        let review = authority.preview(
            device,
            PublicationRequest {
                anchor,
                body: &oversized,
                key: RequestKey(draft.id.id),
                expires_at: LATER,
            },
            NOW,
        )?;
        let readers = review.readers().clone();
        Ok(PendingPublication {
            draft: draft.id,
            revision: draft.revision,
            intent: authority.confirm(device, review, NOW)?,
            readers,
            instance,
        })
    })?;
    assert!(matches!(
        store.publish(&old_confirmation, NOW),
        Err(StoreError::InvalidNoteBody)
    ));
    assert_eq!(outbox_count(&store)?, 0);
    assert!(store.list_notes(anchor)?.is_empty());
    let saved = store.load_draft(draft.id)?;
    assert!(!saved.published);
    assert_eq!(saved.body, oversized);

    store.update_draft(draft.id, MARKER)?;
    let preview = store.preview_draft(draft.id, NOW, LATER)?;
    let confirmed = store.confirm_publish(&preview, NOW)?;
    assert!(matches!(
        store.publish(&confirmed, NOW)?,
        PublicationOutcome::Recorded(_)
    ));
    assert_eq!(outbox_count(&store)?, 1);
    Ok(())
}

#[test]
fn invitation_binds_two_independent_databases_and_is_single_use() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let owner_path = dir.path().join("owner");
    let member_path = dir.path().join("member");
    let extra_path = dir.path().join("extra");
    let owner_secret = SecretString::from("邀请人本地测试口令");
    let member_secret = SecretString::from("新设备本地测试口令");
    let trust = LocalProjectTrust::in_test_directory(&dir.path().join("trust"))?;
    let mut owner = ProjectStore::create_with_trust(&owner_path, &owner_secret, &trust)?;
    let mut elsewhere = ProjectStore::create(&extra_path, &owner_secret)?;
    let key = owner.device();
    let project = owner.project();
    let offer = owner.issue_invitation(NOW, LATER)?;
    let fingerprint = key.fingerprint();
    assert!(matches!(
        PendingEnrollment::prepare(&offer, &fingerprint, LATER),
        Err(StoreError::InvitationExpired),
    ));
    assert!(matches!(
        PendingEnrollment::prepare(&offer, &elsewhere.device().fingerprint(), NOW),
        Err(StoreError::InvalidEnrollment),
    ));

    let mut first = PendingEnrollment::prepare(&offer, &fingerprint, NOW)?;
    let first_fingerprint = first.fingerprint();
    let second = PendingEnrollment::prepare(&offer, &fingerprint, NOW)?;
    assert_ne!(first_fingerprint, second.fingerprint());
    assert!(matches!(
        elsewhere.accept_enrollment(first.request_card(), &first_fingerprint, NOW),
        Err(StoreError::WrongProject),
    ));
    assert!(matches!(
        owner.accept_enrollment(first.request_card(), &second.fingerprint(), NOW),
        Err(StoreError::InvalidEnrollment),
    ));
    let admission = owner.accept_enrollment(first.request_card(), &first_fingerprint, NOW)?;
    drop(owner);
    let mut owner = ProjectStore::open_with_trust(&owner_path, &owner_secret, &trust)?;
    assert_eq!(
        owner.accept_enrollment(first.request_card(), &first_fingerprint, NOW)?,
        admission
    );
    assert!(matches!(
        owner.accept_enrollment(second.request_card(), &second.fingerprint(), NOW),
        Err(StoreError::InvitationUsed),
    ));
    assert!(matches!(
        first.complete(&member_path, &member_secret, "{}", NOW),
        Err(StoreError::InvalidEnrollment),
    ));
    assert!(!member_path.exists());
    let mut member = first.complete(&member_path, &member_secret, &admission, NOW)?;
    assert_eq!(member.project(), project);
    assert_ne!(member.device(), key);
    assert_eq!(member.device().fingerprint(), first_fingerprint);
    assert_eq!(
        member.verified_members()?,
        BTreeSet::from([key, member.device()])
    );
    assert_eq!(owner.verified_members()?, member.verified_members()?);
    assert!(member.list_plans()?.is_empty());
    assert!(!member.can_manage_membership());
    assert!(matches!(
        member.issue_invitation(NOW, LATER),
        Err(StoreError::NotMaintainer)
    ));
    assert!(matches!(
        first.complete(&dir.path().join("clone"), &member_secret, &admission, NOW),
        Err(StoreError::InvalidEnrollment),
    ));
    let candidate = member.device();
    drop(member);
    let reopened = ProjectStore::open_expected(&member_path, &member_secret, project)?;
    assert_eq!(reopened.device(), candidate);
    owner.remove_member(candidate)?;
    assert!(matches!(
        owner.accept_enrollment(first.request_card(), &first_fingerprint, NOW),
        Err(StoreError::InvalidEnrollment),
    ));
    Ok(())
}

#[test]
fn an_old_encrypted_snapshot_cannot_revive_membership() -> Result<(), StoreError> {
    let dir = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let path = dir.path().join("current");
    let old = dir.path().join("old");
    let trust = LocalProjectTrust::in_test_directory(&dir.path().join("trust"))?;
    let passphrase = SecretString::from("本地存储测试口令");
    let mut store = ProjectStore::create_with_trust(&path, &passphrase, &trust)?;
    let reader = ProjectDeviceKey::generate(store.project())?.public_key();
    let author = store.device();
    store.register_verified_member(reader)?;
    let plan = store.create_plan("归还指南")?;
    let page = store.create_page(plan.id, "闭馆后办理", BTreeSet::from([author, reader]))?;
    let paragraph = store.add_paragraph(page.id, "门房代收")?;
    let draft = store.create_draft(paragraph.anchor, MARKER)?;
    let preview = store.preview_draft(draft.id, NOW, LATER)?;
    drop(store);
    fs::copy(&path, &old).map_err(|_| StoreError::Storage)?;

    let mut current = ProjectStore::open_with_trust(&path, &passphrase, &trust)?;
    assert!(matches!(
        ProjectStore::open_with_trust(&old, &passphrase, &trust),
        Err(StoreError::Busy)
    ));
    current.remove_member(reader)?;
    drop(current);
    assert!(matches!(
        ProjectStore::open_with_trust(&old, &passphrase, &trust),
        Err(StoreError::TrustMismatch)
    ));

    let mut stale = ProjectStore::open(&old, &passphrase)?;
    assert!(stale.is_cache_only());
    assert!(stale.verified_members()?.contains(&reader));
    assert!(matches!(
        stale.establish_trust(&trust),
        Err(StoreError::AuthorityRequired)
    ));
    assert!(matches!(
        stale.issue_invitation(NOW, LATER),
        Err(StoreError::AuthorityRequired)
    ));
    assert!(matches!(
        stale.replace_readers(page.id, BTreeSet::from([author, reader])),
        Err(StoreError::AuthorityRequired)
    ));
    assert!(matches!(
        stale.confirm_publish(&preview, NOW),
        Err(StoreError::AuthorityRequired)
    ));
    assert_eq!(stale.load_draft(draft.id)?.body, MARKER);
    assert_eq!(
        stale.update_draft(draft.id, "旧库只可保存私人草稿")?.body,
        "旧库只可保存私人草稿"
    );
    Ok(())
}

#[test]
fn paragraph_order_survives_edits_encrypted_upgrade_and_a_failed_append() -> Result<(), StoreError>
{
    let directory = tempfile::tempdir().map_err(|_| StoreError::Storage)?;
    let file = directory.path().join("project.db");
    let phrase = SecretString::from("a synthetic reading order fixture");
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("authority"))?;
    let mut store = ProjectStore::create_with_trust(&file, &phrase, &trust)?;
    let plan = store.create_plan("Reading order")?;
    let page = store.create_page(plan.id, "Passages", [store.device()].into())?;
    for (id, body) in [(200, "First"), (100, "Second")] {
        store.change(|db, authority, _| {
            content::record_paragraph(
                db,
                authority,
                (page.id, ParagraphId(id), ParagraphVersion(1)),
                body,
            )
        })?;
    }
    let paragraphs = store.list_paragraphs(page.id)?;
    let [first, second] = paragraphs.as_slice() else {
        return Err(StoreError::Storage);
    };
    assert!(first.anchor.paragraph.0 > second.anchor.paragraph.0);
    store.replace_paragraph(first.anchor, "Revised first")?;
    let bodies = |store: &ProjectStore| -> Result<Vec<String>, StoreError> {
        Ok(store
            .list_paragraphs(page.id)?
            .into_iter()
            .map(|p| p.body)
            .collect())
    };
    assert_eq!(bodies(&store)?, ["Revised first", "Second"]);
    store
        .conn
        .execute_batch("DROP TABLE paragraph_positions; PRAGMA user_version = 1;")?;
    drop(store);

    let mut store = ProjectStore::open_with_trust(&file, &phrase, &trust)?;
    assert_eq!(bodies(&store)?, ["Revised first", "Second"]);
    assert!(matches!(
        ProjectStore::open(&file, &phrase),
        Err(StoreError::Busy)
    ));
    store.conn.execute_batch(
        "CREATE TEMP TRIGGER rejected_paragraph BEFORE INSERT ON paragraphs
         WHEN new.body = 'Failed append' BEGIN SELECT RAISE(ABORT, 'transaction test'); END;",
    )?;
    assert!(store.add_paragraph(page.id, "Failed append").is_err());
    store.add_paragraph(page.id, "Third")?;
    assert_eq!(bodies(&store)?, ["Revised first", "Second", "Third"]);
    let mut positions = store
        .conn
        .prepare("SELECT position FROM paragraph_positions WHERE page_id=?1 ORDER BY position")?;
    assert_eq!(
        positions
            .query_map([page.id.id.0.to_be_bytes()], |row| row.get::<_, i64>(0))?
            .collect::<Result<Vec<_>, _>>()?,
        [1, 2, 3]
    );
    Ok(())
}

fn outbox_count(store: &ProjectStore) -> Result<i64, StoreError> {
    Ok(store
        .conn
        .query_row("SELECT COUNT(*) FROM held_outbox", [], |row| row.get(0))?)
}
