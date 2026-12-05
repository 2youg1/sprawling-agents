// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::*;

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
