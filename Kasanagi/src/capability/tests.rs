// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use secrecy::SecretString;

use super::*;
use crate::identity::ProjectDeviceKey;
use crate::project_store::{DraftId, LocalProjectTrust, StoreError};

mod recovery;
mod reports;

const NOW: PublicationTime = PublicationTime(100);
const EXPIRES: PublicationTime = PublicationTime(200);
const PRIVATE: &str = "仅窄受众可见，闭馆后从西侧归还借伞。";
const WIDE: &str = "请走入口处的楼梯。";

struct Fixture {
    _directory: tempfile::TempDir,
    store: Arc<Mutex<ProjectStore>>,
    owner: ProjectPublicKey,
    private: NoteAnchor,
    wide: NoteAnchor,
}

impl Fixture {
    fn create() -> Result<Self, CapabilityError> {
        let directory = tempfile::tempdir().map_err(|_| CapabilityError::ServiceUnavailable)?;
        let trust = LocalProjectTrust::in_test_directory(&directory.path().join("independent"))?;
        let mut store = ProjectStore::create_with_trust(
            &directory.path().join("project"),
            &SecretString::from("合成项目口令"),
            &trust,
        )?;
        let owner = store.device();
        let reader = ProjectDeviceKey::generate(store.project())?.public_key();
        let outside_private = ProjectDeviceKey::generate(store.project())?.public_key();
        store.register_verified_member(reader)?;
        store.register_verified_member(outside_private)?;
        let private_plan = store.create_plan("密闭计划")?;
        let private_page =
            store.create_page(private_plan.id, "小组讨论", BTreeSet::from([owner, reader]))?;
        let private = store.add_paragraph(private_page.id, PRIVATE)?.anchor;
        let public_plan = store.create_plan("全组计划")?;
        let public_page = store.create_page(
            public_plan.id,
            "全组讨论",
            BTreeSet::from([owner, reader, outside_private]),
        )?;
        let wide = store.add_paragraph(public_page.id, WIDE)?.anchor;
        Ok(Self {
            _directory: directory,
            store: Arc::new(Mutex::new(store)),
            owner,
            private,
            wide,
        })
    }

    fn issue(
        &self,
        scope: GrantScope,
    ) -> Result<(CapabilitySession, CapabilityRevocation), CapabilityError> {
        let mut store = self
            .store
            .lock()
            .map_err(|_| CapabilityError::ServiceUnavailable)?;
        let token = issue_capability(&mut store, scope, NOW)?;
        let revoke = token.revocation();
        Ok((
            CapabilitySession::open(Arc::clone(&self.store), token),
            revoke,
        ))
    }

    fn scope(
        &self,
        holder: u128,
        sources: Vec<NoteAnchor>,
        actions: impl IntoIterator<Item = CapabilityAction>,
    ) -> GrantScope {
        GrantScope {
            holder: AgentId(holder),
            task: TaskId(1),
            reviewer: self.owner,
            sources,
            actions: actions.into_iter().collect(),
            discussion: None,
            child: None,
            expires_at: EXPIRES,
        }
    }
}

fn select(anchor: NoteAnchor) -> ResourceSelector {
    ResourceSelector {
        page: anchor.page,
        paragraph: anchor.paragraph,
        revision: anchor.paragraph_version,
    }
}

#[test]
fn result_adoption_and_agent_draft_creation_preserve_oversized_text_for_editing()
-> Result<(), CapabilityError> {
    let fixture = Fixture::create()?;
    let scope = fixture.scope(
        1,
        vec![fixture.private],
        [
            CapabilityAction::DraftCreate,
            CapabilityAction::ResultReturn,
        ],
    );
    let (mut session, _) = fixture.issue(scope)?;
    let body = "雨".repeat(crate::group::MAX_NOTE_BODY_BYTES / "雨".len() + 1);
    let receipt = |reply| {
        let CapabilityReply::Receipt { receipt, .. } = reply else {
            return Err(CapabilityError::InvalidRecord);
        };
        u128::from_str_radix(&receipt, 16).map_err(|_| CapabilityError::InvalidRecord)
    };
    let direct = receipt(session.call(
        CapabilityCall::DraftCreate {
            source: select(fixture.private),
            body: body.clone(),
            request: RequestKey(1),
        },
        NOW,
    )?)?;
    let result = receipt(session.call(
        CapabilityCall::ResultReturn {
            body: body.clone(),
            request: RequestKey(2),
        },
        NOW,
    )?)?;
    let mut store = fixture
        .store
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    let adopted = adopt_agent_result(&mut store, result, fixture.private)?;
    for draft in [DraftId::from_ids(store.project(), direct), adopted] {
        assert_eq!(store.load_draft(draft)?.body, body);
        assert!(matches!(
            store.preview_draft(draft, NOW, EXPIRES),
            Err(StoreError::InvalidNoteBody)
        ));
        let editable = store.update_draft(draft, PRIVATE)?;
        assert!(!editable.published);
        assert_eq!(editable.origin, crate::project_store::DraftOrigin::Agent);
        store.preview_draft(draft, NOW, EXPIRES)?;
    }
    assert!(store.list_notes(fixture.private)?.is_empty());
    Ok(())
}

#[test]
fn scope_lists_only_its_plans_and_reads_only_the_exact_current_paragraph()
-> Result<(), CapabilityError> {
    let fixture = Fixture::create()?;
    let scope = fixture.scope(
        1,
        vec![fixture.private],
        [CapabilityAction::PlanList, CapabilityAction::ParagraphGet],
    );
    let (mut session, _) = fixture.issue(scope)?;
    assert_eq!(
        session.tools(NOW)?,
        vec![CapabilityAction::PlanList, CapabilityAction::ParagraphGet]
    );
    let reply = session.call(CapabilityCall::PlanList, NOW)?;
    assert!(
        matches!(reply, CapabilityReply::Plans { items, next_cursor: None } if items.len() == 1 && items.iter().all(|plan| plan.title == "密闭计划"))
    );
    assert!(
        matches!(session.call(CapabilityCall::ParagraphGet { source: select(fixture.private) }, NOW)?, CapabilityReply::Paragraph { body, .. } if body == PRIVATE)
    );
    assert!(matches!(
        session.call(
            CapabilityCall::ParagraphGet {
                source: select(fixture.wide)
            },
            NOW
        ),
        Err(CapabilityError::ResourceDenied)
    ));
    assert!(matches!(
        session.call(
            CapabilityCall::ParagraphGet {
                source: ResourceSelector {
                    revision: ParagraphVersion(99),
                    ..select(fixture.private)
                }
            },
            NOW
        ),
        Err(CapabilityError::ResourceDenied)
    ));
    assert!(matches!(
        session.call(CapabilityCall::PlanList, EXPIRES),
        Err(CapabilityError::Expired)
    ));
    Ok(())
}

#[test]
fn draft_retry_is_metadata_only_and_never_publishes_as_a_human() -> Result<(), CapabilityError> {
    let fixture = Fixture::create()?;
    let (mut session, _) =
        fixture.issue(fixture.scope(1, vec![fixture.private], [CapabilityAction::DraftCreate]))?;
    let submit = |body: &str| CapabilityCall::DraftCreate {
        source: select(fixture.private),
        body: body.into(),
        request: RequestKey(1),
    };
    let first = session.call(submit(PRIVATE), NOW)?;
    let retry = session.call(submit(PRIVATE), NOW)?;
    assert!(!serde_json::to_string(&retry)?.contains(PRIVATE));
    assert!(
        matches!((first, retry), (CapabilityReply::Receipt { receipt: a, replayed: false }, CapabilityReply::Receipt { receipt: b, replayed: true }) if a == b)
    );
    assert!(matches!(
        session.call(submit(WIDE), NOW),
        Err(CapabilityError::RequestConflict)
    ));
    let mut store = fixture
        .store
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    assert!(store.list_notes(fixture.private)?.is_empty());
    let drafts = store.list_drafts(fixture.private)?;
    assert_eq!(drafts.len(), 1);
    assert!(drafts.iter().all(|draft| draft.body == PRIVATE
        && !draft.published
        && draft.origin == crate::project_store::DraftOrigin::Agent));
    let tx = store.transaction()?;
    let count: u32 = tx.query_row(
        "SELECT count(*) FROM capability_effects WHERE action='draft_create'",
        [],
        |row| row.get(0),
    )?;
    assert_eq!(count, 1);
    Ok(())
}

#[test]
fn human_review_of_an_agent_draft_still_checks_original_source_readers()
-> Result<(), CapabilityError> {
    use crate::project_store::{Draft, DraftOrigin, PageRef};

    let fixture = Fixture::create()?;
    let (mut session, _) =
        fixture.issue(fixture.scope(1, vec![fixture.private], [CapabilityAction::DraftCreate]))?;
    for key in [10, 11] {
        session.call(
            CapabilityCall::DraftCreate {
                source: select(fixture.private),
                body: PRIVATE.into(),
                request: RequestKey(key),
            },
            NOW,
        )?;
    }
    let mut store = fixture
        .store
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    let [first, second]: [Draft; 2] = store
        .list_drafts(fixture.private)?
        .try_into()
        .map_err(|_| CapabilityError::InvalidRecord)?;
    let preview = store.preview_draft(first.id, NOW, EXPIRES)?;
    let intent = store.confirm_publish(&preview, NOW)?;
    store.publish(&intent, NOW)?;
    let first_note = store.list_notes(fixture.private)?;
    assert!(
        matches!(first_note.as_slice(), [note] if note.origin == DraftOrigin::Agent && note.body == PRIVATE)
    );

    let wide_readers = store
        .authority()
        .readers_for(fixture.wide)
        .map_err(|_| CapabilityError::InvalidRecord)?
        .clone();
    let page = PageRef::from_ids(fixture.private.project, fixture.private.page);
    store.replace_readers(page, wide_readers)?;
    assert!(matches!(
        store.preview_draft(second.id, NOW, EXPIRES),
        Err(StoreError::AgentOriginUnavailable)
    ));
    Ok(())
}

#[test]
fn inherited_context_cannot_leave_for_a_wider_discussion_and_revocation_follows_the_chain()
-> Result<(), CapabilityError> {
    use CapabilityAction::{DiscussionPost, ParagraphGet, ResultReturn, TaskDelegate};

    let fixture = Fixture::create()?;
    let grandchild = fixture.scope(3, vec![fixture.wide], [ResultReturn]);
    let mut child = fixture.scope(
        2,
        vec![fixture.wide],
        [DiscussionPost, TaskDelegate, ResultReturn],
    );
    child.discussion = Some(fixture.wide);
    child.child = Some(Box::new(grandchild));
    let mut parent = fixture.scope(
        1,
        vec![fixture.private, fixture.wide],
        [ParagraphGet, DiscussionPost, TaskDelegate, ResultReturn],
    );
    parent.discussion = Some(fixture.wide);
    parent.child = Some(Box::new(child));
    let (mut parent, revoke) = fixture.issue(parent)?;
    assert!(
        matches!(parent.call(CapabilityCall::ParagraphGet { source: select(fixture.private) }, NOW)?, CapabilityReply::Paragraph { body, .. } if body == PRIVATE)
    );
    assert!(matches!(
        parent.call(
            CapabilityCall::DiscussionPost {
                body: "概括".into(),
                request: RequestKey(1)
            },
            NOW
        ),
        Err(CapabilityError::DisclosureDenied)
    ));
    let reply = parent.call(
        CapabilityCall::TaskDelegate {
            request: RequestKey(2),
        },
        NOW,
    )?;
    let CapabilityReply::Receipt {
        receipt,
        replayed: false,
    } = reply
    else {
        return Err(CapabilityError::InvalidRecord);
    };
    let launch = parent
        .take_next_child(NOW)?
        .ok_or(CapabilityError::InvalidRecord)?;
    assert_eq!(launch.receipt, receipt);
    assert_eq!(launch.holder, AgentId(2));
    assert_eq!(launch.task, TaskId(1));
    let mut child = launch.session;
    assert!(parent.take_child(&receipt, NOW)?.is_none());
    assert!(matches!(
        child.call(
            CapabilityCall::DiscussionPost {
                body: "并未逐字引用".into(),
                request: RequestKey(1)
            },
            NOW
        ),
        Err(CapabilityError::DisclosureDenied)
    ));
    let reply = child.call(
        CapabilityCall::TaskDelegate {
            request: RequestKey(2),
        },
        NOW,
    )?;
    let CapabilityReply::Receipt {
        receipt,
        replayed: false,
    } = reply
    else {
        return Err(CapabilityError::InvalidRecord);
    };
    let mut grandchild = child
        .take_child(&receipt, NOW)?
        .ok_or(CapabilityError::InvalidRecord)?;
    assert!(matches!(
        grandchild.call(
            CapabilityCall::ResultReturn {
                body: PRIVATE.into(),
                request: RequestKey(1)
            },
            NOW
        )?,
        CapabilityReply::Receipt {
            replayed: false,
            ..
        }
    ));
    let mut store = fixture
        .store
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    let results = list_agent_results(&mut store)?;
    assert!(
        matches!(results.as_slice(), [result] if result.holder == AgentId(3)
        && result.sources.contains(&fixture.private) && result.sources.contains(&fixture.wide)
        && result.body == PRIVATE)
    );
    let [result] = results.as_slice() else {
        return Err(CapabilityError::InvalidRecord);
    };
    assert!(list_agent_task_results(&mut store, TaskId(2))?.is_empty());
    assert!(matches!(
        adopt_agent_result(&mut store, result.receipt_id, fixture.wide),
        Err(CapabilityError::DisclosureDenied)
    ));
    let draft = adopt_agent_result(&mut store, result.receipt_id, fixture.private)?;
    assert_eq!(
        adopt_agent_result(&mut store, result.receipt_id, fixture.private)?,
        draft
    );
    let draft = store.load_draft(draft)?;
    assert_eq!(draft.origin, crate::project_store::DraftOrigin::Agent);
    assert_eq!(draft.body, PRIVATE);
    assert!(!draft.published);
    revoke_capability(&mut store, revoke)?;
    drop(store);
    assert!(matches!(
        grandchild.tools(NOW),
        Err(CapabilityError::Revoked)
    ));

    let mut separate = fixture.scope(4, vec![fixture.wide], [DiscussionPost]);
    separate.discussion = Some(fixture.wide);
    let (mut separate, _) = fixture.issue(separate)?;
    separate.call(
        CapabilityCall::DiscussionPost {
            body: WIDE.into(),
            request: RequestKey(1),
        },
        NOW,
    )?;
    let mut store = fixture
        .store
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    let discussion = list_agent_discussion(&mut store, fixture.wide)?;
    assert!(
        matches!(discussion.as_slice(), [entry] if entry.body == WIDE && entry.sources == [fixture.wide])
    );
    assert!(list_agent_discussion(&mut store, fixture.private)?.is_empty());
    Ok(())
}

#[test]
fn policy_changes_and_foreign_project_anchors_are_refused() -> Result<(), CapabilityError> {
    let fixture = Fixture::create()?;
    let other = Fixture::create()?;
    assert!(matches!(
        other.issue(other.scope(1, vec![fixture.private], [CapabilityAction::PlanList])),
        Err(CapabilityError::ResourceDenied)
    ));
    let (session, _) =
        fixture.issue(fixture.scope(2, vec![fixture.private], [CapabilityAction::PlanList]))?;
    let mut store = fixture
        .store
        .lock()
        .map_err(|_| CapabilityError::ServiceUnavailable)?;
    store.replace_paragraph(fixture.private, WIDE)?;
    drop(store);
    assert!(matches!(
        session.tools(NOW),
        Err(CapabilityError::StalePolicy)
    ));
    Ok(())
}
