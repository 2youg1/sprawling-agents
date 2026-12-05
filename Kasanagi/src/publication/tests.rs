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
    anchor: NoteAnchor,
}

impl ProjectFixture {
    fn create() -> Result<Self, PublicationError> {
        let mut authority = PublicationAuthority::create()?;
        let project = authority.project();
        let author = ProjectDeviceKey::generate(project)?;
        let reader = ProjectDeviceKey::generate(project)?;
        for device in [&author, &reader] {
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
