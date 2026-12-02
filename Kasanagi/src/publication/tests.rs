// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::sync::Mutex;

use super::*;

const NOW: PublicationTime = PublicationTime(10);
const DEADLINE: PublicationTime = PublicationTime(30);
const PAGE: PageId = PageId(1);
const PARAGRAPH: ParagraphId = ParagraphId(2);
const REVISION: ParagraphVersion = ParagraphVersion(3);
const KEY: RequestKey = RequestKey(4);
const BODY: &str = "请闭馆后把借来的雨伞放回入口旁。";
const REVISED_BODY: &str = "请闭馆后把借来的雨伞放回阅览室。";

struct ProjectFixture {
    authority: PublicationAuthority,
    author: ProjectDeviceKey,
    reader: ProjectDeviceKey,
    another_member: ProjectDeviceKey,
    anchor: NoteAnchor,
}

impl ProjectFixture {
    fn create() -> Result<Self, PublicationError> {
        let mut authority = PublicationAuthority::create()?;
        let project = authority.project();
        let author = ProjectDeviceKey::generate(project)?;
        let reader = ProjectDeviceKey::generate(project)?;
        let another_member = ProjectDeviceKey::generate(project)?;
        for device in [&author, &reader, &another_member] {
            authority.register_verified_member(device.public_key())?;
        }
        let page_version = authority.replace_page(
            PAGE,
            BTreeSet::from([author.public_key(), reader.public_key()]),
            BTreeMap::from([(PARAGRAPH, REVISION)]),
        )?;
        let anchor = NoteAnchor {
            project,
            page: PAGE,
            page_version,
            paragraph: PARAGRAPH,
            paragraph_version: REVISION,
        };
        Ok(Self {
            authority,
            author,
            reader,
            another_member,
            anchor,
        })
    }

    fn confirm(&mut self, body: &str) -> Result<PublicationIntent, PublicationError> {
        let preview = self
            .authority
            .preview(&self.author, request(self.anchor, body), NOW)?;
        self.authority.confirm(&self.author, preview, NOW)
    }
}

fn request(anchor: NoteAnchor, body: &str) -> PublicationRequest<'_> {
    PublicationRequest {
        anchor,
        body,
        key: KEY,
        expires_at: DEADLINE,
    }
}

#[test]
fn only_reviewed_consented_fields_can_be_published_and_receipts_omit_the_body()
-> Result<(), PublicationError> {
    let mut project = ProjectFixture::create()?;
    let preview = project
        .authority
        .preview(&project.author, request(project.anchor, BODY), NOW)?;
    assert_eq!(preview.holder(), project.author.public_key());
    assert_eq!(preview.request().anchor, project.anchor);
    assert_eq!(preview.request().key, KEY);
    assert_eq!(preview.request().expires_at, DEADLINE);
    assert_eq!(preview.request().body, BODY);
    assert_eq!(
        *preview.readers(),
        BTreeSet::from([project.author.public_key(), project.reader.public_key()])
    );
    let intent = project.authority.confirm(&project.author, preview, NOW)?;

    assert_eq!(
        project
            .authority
            .consume(&project.author, &intent, REVISED_BODY, NOW),
        Err(PublicationError::BodyChanged)
    );
    assert_eq!(
        project
            .authority
            .consume(&project.reader, &intent, BODY, NOW),
        Err(PublicationError::WrongHolder)
    );
    let receipt = PublicationReceipt { request: KEY };
    assert_eq!(
        project
            .authority
            .consume(&project.author, &intent, BODY, NOW)?,
        PublicationOutcome::Recorded(receipt)
    );
    assert!(matches!(
        project.confirm(REVISED_BODY),
        Err(PublicationError::RequestConflict)
    ));
    let retry = project
        .authority
        .consume(&project.author, &intent, BODY, DEADLINE)?;
    assert_eq!(retry, PublicationOutcome::Replayed(receipt));
    assert!(!format!("{retry:?}").contains(BODY));

    project
        .authority
        .remove_member(project.author.public_key())?;
    assert_eq!(
        project
            .authority
            .consume(&project.author, &intent, BODY, DEADLINE),
        Err(PublicationError::UnverifiedMember)
    );
    Ok(())
}

#[test]
fn newly_generated_device_and_another_authority_cannot_inherit_the_authors_intent()
-> Result<(), PublicationError> {
    let mut project = ProjectFixture::create()?;
    let mut elsewhere = ProjectFixture::create()?;
    let replacement = ProjectDeviceKey::generate(project.authority.project())?;
    let preview = project
        .authority
        .preview(&project.author, request(project.anchor, BODY), NOW)?;
    assert!(matches!(
        project.authority.confirm(&replacement, preview, NOW),
        Err(PublicationError::WrongHolder)
    ));
    assert!(matches!(
        project
            .authority
            .preview(&replacement, request(project.anchor, BODY), NOW),
        Err(PublicationError::UnverifiedMember)
    ));
    assert_eq!(
        project
            .authority
            .register_verified_member(elsewhere.author.public_key()),
        Err(PublicationError::WrongProject)
    );
    project
        .authority
        .register_verified_member(replacement.public_key())?;
    assert!(matches!(
        project
            .authority
            .preview(&replacement, request(project.anchor, BODY), NOW),
        Err(PublicationError::NotPageReader)
    ));
    assert!(matches!(
        elsewhere
            .authority
            .preview(&elsewhere.author, request(project.anchor, BODY), NOW),
        Err(PublicationError::WrongProject)
    ));

    let intent = project.confirm(BODY)?;
    assert_eq!(
        elsewhere
            .authority
            .consume(&elsewhere.author, &intent, BODY, NOW),
        Err(PublicationError::WrongProject)
    );
    assert_eq!(
        project.authority.consume(&replacement, &intent, BODY, NOW),
        Err(PublicationError::WrongHolder)
    );
    Ok(())
}

#[test]
fn two_pages_keep_distinct_readers_and_an_old_audience_never_becomes_current_again()
-> Result<(), PublicationError> {
    let mut project = ProjectFixture::create()?;
    let original_reader = project.reader.public_key();
    let author = project.author.public_key();
    let new_reader = project.another_member.public_key();
    let second_page = PageId(8);
    let second_version = project.authority.replace_page(
        second_page,
        BTreeSet::from([author, new_reader]),
        BTreeMap::from([(PARAGRAPH, REVISION)]),
    )?;
    let second_anchor = NoteAnchor {
        page: second_page,
        page_version: second_version,
        ..project.anchor
    };
    assert!(matches!(
        project
            .authority
            .preview(&project.reader, request(second_anchor, BODY), NOW),
        Err(PublicationError::NotPageReader)
    ));
    assert!(matches!(
        project
            .authority
            .preview(&project.another_member, request(project.anchor, BODY), NOW),
        Err(PublicationError::NotPageReader)
    ));
    let preview =
        project
            .authority
            .preview(&project.another_member, request(second_anchor, BODY), NOW)?;
    assert_eq!(*preview.readers(), BTreeSet::from([author, new_reader]));

    let delayed = project.confirm(BODY)?;
    project
        .authority
        .replace_readers(PAGE, BTreeSet::from([author, new_reader]))?;
    assert_eq!(
        project
            .authority
            .consume(&project.author, &delayed, BODY, NOW),
        Err(PublicationError::AudienceChanged)
    );
    project
        .authority
        .replace_readers(PAGE, BTreeSet::from([author, original_reader]))?;
    assert_eq!(
        project
            .authority
            .consume(&project.author, &delayed, BODY, NOW),
        Err(PublicationError::StalePolicy)
    );
    let fresh = project.confirm(BODY)?;
    assert_eq!(
        project
            .authority
            .consume(&project.author, &fresh, BODY, NOW)?,
        PublicationOutcome::Recorded(PublicationReceipt { request: KEY })
    );
    project
        .authority
        .replace_readers(PAGE, BTreeSet::from([author, new_reader]))?;
    assert!(matches!(
        project.confirm(BODY),
        Err(PublicationError::RequestConflict)
    ));
    assert_eq!(
        project
            .authority
            .consume(&project.author, &fresh, BODY, NOW)?,
        PublicationOutcome::Replayed(PublicationReceipt { request: KEY })
    );
    Ok(())
}

#[test]
fn removed_members_readers_and_anchors_cannot_reuse_a_queued_intent() -> Result<(), PublicationError>
{
    let mut project = ProjectFixture::create()?;
    let old_intent = project.confirm(BODY)?;
    let reader = project.reader.public_key();
    project.authority.remove_member(reader)?;
    project.authority.register_verified_member(reader)?;
    assert!(matches!(
        project
            .authority
            .preview(&project.reader, request(project.anchor, BODY), NOW),
        Err(PublicationError::NotPageReader)
    ));
    assert_eq!(
        project
            .authority
            .consume(&project.author, &old_intent, BODY, NOW),
        Err(PublicationError::AudienceChanged)
    );
    let preview = project
        .authority
        .preview(&project.author, request(project.anchor, BODY), NOW)?;
    let pending = project.confirm(BODY)?;
    let current_page = project.authority.replace_page(
        PAGE,
        BTreeSet::from([project.author.public_key()]),
        BTreeMap::new(),
    )?;
    assert!(matches!(
        project.authority.confirm(&project.author, preview, NOW),
        Err(PublicationError::StaleAnchor)
    ));
    assert_eq!(
        project
            .authority
            .consume(&project.author, &pending, BODY, NOW),
        Err(PublicationError::StaleAnchor)
    );
    let removed = NoteAnchor {
        page_version: current_page,
        ..project.anchor
    };
    assert!(matches!(
        project
            .authority
            .preview(&project.author, request(removed, BODY), NOW),
        Err(PublicationError::StaleAnchor)
    ));
    Ok(())
}

#[test]
fn replacing_an_intent_stops_its_original_body_and_its_cancellation() -> Result<(), PublicationError>
{
    let mut project = ProjectFixture::create()?;
    let old = project.confirm(BODY)?;
    let changed = project.confirm(REVISED_BODY)?;
    assert_eq!(
        project.authority.consume(&project.author, &old, BODY, NOW),
        Err(PublicationError::InactiveIntent)
    );
    project.authority.cancel(&project.author, &old)?;
    assert_eq!(
        project
            .authority
            .consume(&project.author, &changed, REVISED_BODY, NOW)?,
        PublicationOutcome::Recorded(PublicationReceipt { request: KEY })
    );
    assert_eq!(
        project.authority.consume(&project.author, &old, BODY, NOW),
        Err(PublicationError::RequestConflict)
    );
    Ok(())
}

#[test]
fn cancellation_and_reconfirmation_never_restore_an_older_generation()
-> Result<(), PublicationError> {
    let mut project = ProjectFixture::create()?;
    let cancelled = project.confirm(BODY)?;
    project.authority.cancel(&project.author, &cancelled)?;
    assert_eq!(
        project
            .authority
            .consume(&project.author, &cancelled, BODY, NOW),
        Err(PublicationError::InactiveIntent)
    );
    let latest = project.confirm(BODY)?;
    assert_eq!(
        project
            .authority
            .consume(&project.author, &cancelled, BODY, NOW),
        Err(PublicationError::InactiveIntent)
    );
    assert_eq!(
        project
            .authority
            .consume(&project.author, &latest, BODY, NOW)?,
        PublicationOutcome::Recorded(PublicationReceipt { request: KEY })
    );
    Ok(())
}

#[test]
fn exact_deadline_rejects_unconfirmed_and_unconsumed_intents() -> Result<(), PublicationError> {
    let mut project = ProjectFixture::create()?;
    let preview = project
        .authority
        .preview(&project.author, request(project.anchor, BODY), NOW)?;
    let intent = project.confirm(BODY)?;
    assert!(matches!(
        project
            .authority
            .confirm(&project.author, preview, DEADLINE),
        Err(PublicationError::Expired)
    ));
    assert_eq!(
        project
            .authority
            .consume(&project.author, &intent, BODY, DEADLINE),
        Err(PublicationError::Expired)
    );
    Ok(())
}

#[test]
fn concurrent_retries_record_only_once_and_request_keys_are_holder_scoped()
-> Result<(), PublicationError> {
    let mut project = ProjectFixture::create()?;
    let intent = project.confirm(BODY)?;
    let other_preview =
        project
            .authority
            .preview(&project.reader, request(project.anchor, REVISED_BODY), NOW)?;
    let other_intent = project
        .authority
        .confirm(&project.reader, other_preview, NOW)?;
    let receipt = PublicationReceipt { request: KEY };
    let authority = Mutex::new(project.authority);
    let author = &project.author;
    let submit = || {
        let mut authority = match authority.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        authority.consume(author, &intent, BODY, NOW)
    };
    std::thread::scope(|scope| {
        let first = scope.spawn(submit);
        let second = submit();
        let joined = first.join();
        assert!(matches!((joined, second),
            (Ok(Ok(PublicationOutcome::Recorded(first))), Ok(PublicationOutcome::Replayed(second)))
            | (Ok(Ok(PublicationOutcome::Replayed(first))), Ok(PublicationOutcome::Recorded(second)))
            if first == receipt && second == receipt
        ));
    });
    let mut authority = match authority.into_inner() {
        Ok(authority) => authority,
        Err(poisoned) => poisoned.into_inner(),
    };
    assert_eq!(
        authority.consume(&project.reader, &other_intent, REVISED_BODY, NOW)?,
        PublicationOutcome::Recorded(receipt)
    );
    Ok(())
}

#[test]
fn authentic_signature_binds_the_approved_request_key() -> Result<(), PublicationError> {
    let mut project = ProjectFixture::create()?;
    let mut intent = project.confirm(BODY)?;
    intent.terms.key = RequestKey(19);
    assert_eq!(
        project
            .authority
            .consume(&project.author, &intent, BODY, NOW),
        Err(PublicationError::InvalidSignature)
    );
    Ok(())
}
