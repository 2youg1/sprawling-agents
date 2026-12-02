// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::fs;
use std::path::Path;

use super::*;

#[test]
fn whole_project_rollback_cannot_reissue_but_independently_current_reopen_accepts_new_review()
-> Result<(), CapabilityError> {
    let directory = tempfile::tempdir().map_err(|_| CapabilityError::ServiceUnavailable)?;
    let path = directory.path().join("live");
    let restored = directory.path().join("restored");
    let before_revocation = directory.path().join("before-revocation");
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("independent"))?;
    let passphrase = SecretString::from("独立授权检查点测试口令");
    let mut current = ProjectStore::create_with_trust(&path, &passphrase, &trust)?;
    let reviewer = current.device();
    let plan = current.create_plan("旧文件仍含有效签名")?;
    let page = current.create_page(plan.id, "待回放页", BTreeSet::from([reviewer]))?;
    let anchor = current.add_paragraph(page.id, PRIVATE)?.anchor;
    let scope = |holder| GrantScope {
        holder: AgentId(holder),
        task: TaskId(1),
        reviewer,
        sources: vec![anchor],
        actions: BTreeSet::from([
            CapabilityAction::ParagraphGet,
            CapabilityAction::DraftCreate,
        ]),
        discussion: None,
        child: None,
        expires_at: EXPIRES,
    };
    let mut child = scope(4);
    child.actions = BTreeSet::from([CapabilityAction::ParagraphGet]);
    let mut parent = scope(1);
    parent.actions.insert(CapabilityAction::TaskDelegate);
    parent.child = Some(Box::new(child));
    let parent = issue_capability(&mut current, parent, NOW)?;
    let previously_issued = issue_capability(&mut current, scope(2), NOW)?;
    let revoke = parent.revocation();
    let current = Arc::new(Mutex::new(current));
    let mut parent = CapabilitySession::open(Arc::clone(&current), parent);
    let CapabilityReply::Receipt {
        receipt,
        replayed: false,
    } = parent.call(
        CapabilityCall::TaskDelegate {
            request: RequestKey(1),
        },
        NOW,
    )?
    else {
        return Err(CapabilityError::InvalidRecord);
    };
    let mut old_child = parent
        .take_child(&receipt, NOW)?
        .ok_or(CapabilityError::InvalidRecord)?;
    let get = || CapabilityCall::ParagraphGet {
        source: select(anchor),
    };
    assert!(
        matches!(old_child.call(get(), NOW)?, CapabilityReply::Paragraph { body, .. } if body == PRIVATE)
    );
    let formerly_valid = old_child.token;
    drop(old_child.store);
    drop(parent);
    copy_sqlcipher_snapshot(&path, &restored)?;

    let mut prior = CapabilitySession::open(Arc::clone(&current), previously_issued);
    assert!(
        matches!(prior.call(get(), NOW)?, CapabilityReply::Paragraph { body, .. } if body == PRIVATE)
    );
    prior.call(
        CapabilityCall::DraftCreate {
            source: select(anchor),
            body: PRIVATE.into(),
            request: RequestKey(1),
        },
        NOW,
    )?;
    copy_sqlcipher_snapshot(&path, &before_revocation)?;
    let second_revocation = prior.token.revocation();
    let previously_issued = prior.token;
    let mut writer = current
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    revoke_capability(&mut writer, revoke)?;
    revoke_capability(&mut writer, second_revocation)?;
    drop(writer);
    drop(prior.store);
    drop(current);

    let mut cache = ProjectStore::open(&restored, &passphrase)?;
    assert_eq!(cache.get_paragraph(anchor)?.body, PRIVATE);
    assert!(matches!(
        issue_capability(&mut cache, scope(3), NOW),
        Err(CapabilityError::Store(StoreError::AuthorityRequired))
    ));
    let mut attempted = CapabilitySession::open(Arc::new(Mutex::new(cache)), formerly_valid);
    assert!(matches!(
        attempted.call(get(), NOW),
        Err(CapabilityError::Store(StoreError::AuthorityRequired))
    ));
    assert!(matches!(
        crate::broker::Broker::start(attempted),
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied
            && error.to_string().contains("E_PROJECT_FRESHNESS")
    ));
    for backup in [&restored, &before_revocation] {
        assert!(matches!(
            ProjectStore::open_with_trust(backup, &passphrase, &trust),
            Err(StoreError::TrustMismatch)
        ));
    }

    let mut reopened = ProjectStore::open_with_trust(&path, &passphrase, &trust)?;
    assert_eq!(reopened.list_drafts(anchor)?.len(), 1);
    let confirmed = issue_capability(&mut reopened, scope(3), NOW)?;
    let reopened = Arc::new(Mutex::new(reopened));
    let mut previous_connection = CapabilitySession::open(Arc::clone(&reopened), previously_issued);
    assert!(matches!(
        previous_connection.call(get(), NOW),
        Err(CapabilityError::Unauthorized)
    ));
    let mut confirmed = CapabilitySession::open(reopened, confirmed);
    assert!(
        matches!(confirmed.call(get(), NOW)?, CapabilityReply::Paragraph { body, .. } if body == PRIVATE)
    );
    Ok(())
}

fn copy_sqlcipher_snapshot(from: &Path, to: &Path) -> Result<(), CapabilityError> {
    fs::copy(from, to).map_err(|_| CapabilityError::ServiceUnavailable)?;
    let with_wal = |path: &Path| {
        let mut path = path.as_os_str().to_os_string();
        path.push("-wal");
        path
    };
    let old_wal = with_wal(from);
    if Path::new(&old_wal).exists() {
        fs::copy(old_wal, with_wal(to)).map_err(|_| CapabilityError::ServiceUnavailable)?;
    }
    Ok(())
}

#[test]
fn enrolled_second_device_uses_its_own_active_agent_grant_and_rejects_the_first_devices_bearer()
-> Result<(), CapabilityError> {
    use crate::project_store::PendingEnrollment;

    let directory = tempfile::tempdir().map_err(|_| CapabilityError::ServiceUnavailable)?;
    let trust = LocalProjectTrust::in_test_directory(&directory.path().join("independent"))?;
    let passphrase = SecretString::from("独立双设备测试口令");
    let first_path = directory.path().join("first");
    let second_path = directory.path().join("second");
    let mut first = ProjectStore::create_with_trust(&first_path, &passphrase, &trust)?;
    let offer = first.issue_invitation(NOW, EXPIRES)?;
    let mut pending = PendingEnrollment::prepare(&offer, &first.device().fingerprint(), NOW)?;
    let admission = first.accept_enrollment(pending.request_card(), &pending.fingerprint(), NOW)?;
    let mut second = pending.complete(&second_path, &passphrase, &admission, NOW)?;
    second.establish_trust(&trust)?;
    assert_eq!(first.project(), second.project());
    assert_ne!(first.device(), second.device());

    let prepare = |store: &mut ProjectStore, body: &str| -> Result<_, CapabilityError> {
        let reviewer = store.device();
        let plan = store.create_plan(body)?;
        let page = store.create_page(plan.id, body, BTreeSet::from([reviewer]))?;
        let source = store.add_paragraph(page.id, body)?.anchor;
        let scope = GrantScope {
            holder: AgentId(1),
            task: TaskId(1),
            reviewer,
            sources: vec![source],
            actions: BTreeSet::from([CapabilityAction::ParagraphGet]),
            discussion: None,
            child: None,
            expires_at: EXPIRES,
        };
        Ok((source, issue_capability(store, scope, NOW)?))
    };
    let (source_first, credential_first) = prepare(&mut first, PRIVATE)?;
    let (source_second, credential_second) = prepare(&mut second, WIDE)?;
    let second = Arc::new(Mutex::new(second));
    let mut foreign = CapabilitySession::open(Arc::clone(&second), credential_first);
    assert!(matches!(
        foreign.call(
            CapabilityCall::ParagraphGet {
                source: select(source_second)
            },
            NOW
        ),
        Err(CapabilityError::Unauthorized)
    ));
    let mut scoped = CapabilitySession::open(second, credential_second);
    assert!(matches!(
        scoped.call(
            CapabilityCall::ParagraphGet {
                source: select(source_first)
            },
            NOW
        ),
        Err(CapabilityError::ResourceDenied)
    ));
    assert!(matches!(
        scoped.call(CapabilityCall::ParagraphGet { source: select(source_second) }, NOW)?,
        CapabilityReply::Paragraph { body, .. } if body == WIDE
    ));
    Ok(())
}
